use std::cmp::Reverse;
use std::collections::{ HashMap, HashSet };
use std::error::Error as StdError;
use std::fmt::Write;

use viz_js::VizInstance;
use wasm_bindgen::{ JsValue, UnwrapThrowExt };

use super::parsing::parse_graphviz_object;
use crate::console_log;
use crate::date::FlexibleDate;
use crate::render::resources::{ CalculatedFamilyTree, Edge, EdgeRelation, RectBox };
use crate::resources::{ Person, PersonForRender };

use crate::render::resources::RenderConfig;

const DRAW_SVG: bool = false;
const DEBUG_JSON: bool = false;

pub async fn dot_to_json(dot: &str) -> JsValue {
    let graphviz = VizInstance::new().await;
    let options = viz_js::Options::default();

    if DRAW_SVG {
        let svg = graphviz
            .render_svg_element(dot.to_string(), viz_js::Options::default())
            .expect("Could not render graphviz");

        let document = web_sys::window().unwrap_throw().document().unwrap_throw();
        let body = document.body().unwrap_throw();
        body.set_inner_html(&svg.outer_html());
    }

    if let Ok(json) = graphviz.render_json(dot.to_string(), options) {
        if DEBUG_JSON {
            console_log!("json : {:?}", json);
        }
        return json;
    }

    JsValue::NULL
}

pub fn get_dot(
    nodes: &Vec<i32>,
    edges: &Vec<EdgeRelation>,
    render_config: &RenderConfig
) -> Result<String, Box<dyn StdError>> {
    let estimated_capacity =
        150 + // Header
        nodes.len() * 100 + // Nodes
        edges.len() * 150; // Edges and subgraphs

    let mut dot_output = String::with_capacity(estimated_capacity);
    writeln!(&mut dot_output, "digraph Ancestry {{")?;
    writeln!(
        &mut dot_output,
        "  graph [layout=dot, splines=ortho, rankdir=LR, nodesep={}, ranksep={}];",
        render_config.node.width_distance,
        render_config.node.height_distance
    )?;

    // Define minimum sizes for nodes
    let min_width = render_config.node.height;
    let min_height = render_config.node.width;

    // Add nodes with label, tooltip, shape, and minimum size
    for person in nodes {
        let shape = "rect";
        writeln!(
            &mut dot_output,
            "  \"{}\" [label=\"{}\" shape={} width={} height={} margin=\"0.2,0.2\"];",
            person,
            person,
            shape,
            min_width,
            min_height
        )?;
    }

    // Handle subgraphs and relations
    let mut spouse_relations: Vec<(&i32, &i32)> = Vec::new();
    let mut other_spouse_relations: HashMap<&i32, Vec<(&i32, &i32)>> = HashMap::new();
    let mut child_relations: Vec<(&i32, &i32)> = Vec::new();
    let mut children_map: HashMap<&i32, Vec<&i32>> = HashMap::with_capacity(edges.len());

    for edge_relation in edges {
        match edge_relation {
            EdgeRelation::Spouse(per2, per1) => {
                spouse_relations.push((per2, per1));
            }
            EdgeRelation::Child(per2, per1) => {
                child_relations.push((per2, per1));
                children_map.entry(per2).or_default().push(per1);
            }
            EdgeRelation::OtherSpouse(per3, per2, per1) => {
                other_spouse_relations.entry(per3).or_default().push((per2, per1));
            }
        }
    }

    // Add spouse relations in subgraphs with rank=same
    spouse_relations.sort_unstable_by(|(per2_a, per1_a), (per2_b, per1_b)| {
        per1_a.cmp(per1_b).then_with(|| per2_a.cmp(per2_b))
    });
    let mut parents: HashSet<&i32> = HashSet::new();
    for (per2, per1) in spouse_relations {
        writeln!(
            &mut dot_output,
            "  subgraph cluster_{} {{",
            per1.to_string().replace("-", "neg_")
        )?;
        writeln!(&mut dot_output, "    rankdir=LR;")?;
        writeln!(&mut dot_output, "    label=\"{} et {}\";", per1, per2)?;

        let parent = if child_relations.iter().any(|(p, _)| *p == per1) { &per1 } else { &per2 };
        writeln!(&mut dot_output, "    \"{}_connector_0\" [shape=point, width=0.2];", parent)?;
        writeln!(
            &mut dot_output,
            "    {{rank=same; \"{}\" -> \"{}_connector_0\" ->\"{}\" [dir=none, arrowhead=none, color=\"black:invis:black\"]; }}",
            per1,
            parent,
            per2
        )?;

        if let Some(other_spouces) = other_spouse_relations.get(per2) {
            for (other_per2, other_per1) in other_spouces {
                writeln!(
                    &mut dot_output,
                    "    {{rank=same; \"{}\" ->\"{}\" [dir=none, arrowhead=none, color=\"black\"]; }}",
                    other_per1,
                    other_per2
                )?;
            }
        } else if let Some(other_spouces) = other_spouse_relations.get(per1) {
            for (other_per2, other_per1) in other_spouces {
                writeln!(
                    &mut dot_output,
                    "    {{rank=same; \"{}\" ->\"{}\" [dir=none, arrowhead=none, color=\"black\"]; }}",
                    other_per2,
                    other_per1
                )?;
            }
        }

        parents.insert(parent);
        writeln!(&mut dot_output, "  }}")?;
    }

    // Add child relations with a subgraph for each parent node
    for (parent, children) in &children_map {
        writeln!(&mut dot_output, "  \"{}_connector_1\" [shape=point, width=0.2];", parent)?;
        if parents.contains(parent) {
            writeln!(
                &mut dot_output,
                "  \"{}_connector_0\" -> \"{}_connector_1\" [dir=none, arrowhead=none];",
                parent,
                parent
            )?;
        } else {
            writeln!(
                &mut dot_output,
                "  \"{}\" -> \"{}_connector_1\" [dir=none, arrowhead=none];",
                parent,
                parent
            )?;
        }

        for child in children {
            writeln!(&mut dot_output, "  \"{}_connector_1\" -> \"{}\";", parent, child)?;
        }
    }

    writeln!(&mut dot_output, "}}")?;

    Ok(dot_output)
}

fn rotate_persons(person_map: &HashMap<i32, RectBox>) -> HashMap<i32, RectBox> {
    let mut rotated_persons = HashMap::new();

    for (id, rect) in person_map {
        rotated_persons.insert(*id, (rect.1, rect.0, rect.3, rect.2));
    }

    rotated_persons
}

fn rotate_edges(edges: Vec<Edge>) -> Vec<Edge> {
    let mut rotated_edges = Vec::new();

    for edge in edges {
        match edge {
            Edge::Cicle(c) => {
                rotated_edges.push(Edge::Cicle((c.1, c.0, c.2)));
            }
            Edge::Path(points) => {
                let rotated_points: Vec<(f64, f64)> = points
                    .into_iter()
                    .map(|(x, y)| (y, x))
                    .collect();
                rotated_edges.push(Edge::Path(rotated_points));
            }
            Edge::Polygon(points) => {
                let rotated_points: Vec<(f64, f64)> = points
                    .into_iter()
                    .map(|(x, y)| (y, x))
                    .collect();
                rotated_edges.push(Edge::Polygon(rotated_points));
            }
        }
    }
    rotated_edges
}

pub async fn get_family_tree(
    tree_persons: Vec<PersonForRender>,
    render_config: &RenderConfig,
    person_map: &HashMap<i32, Person>
) -> Result<CalculatedFamilyTree, Box<dyn StdError>> {
    let mut node_details = HashSet::with_capacity(tree_persons.len());
    let mut edges: Vec<EdgeRelation> = Vec::new();

    let mut spouses_added = HashSet::new();

    let mut tree_persons = tree_persons;

    tree_persons.sort_by_key(|person| {
        match person.gender.as_str() {
            "M" => 0,
            "F" => 1,
            _ => 2,
        }
    });

    for person in &tree_persons {
        node_details.insert(person.id);

        // Logic for remarriages
        let mut prev_spouse: Option<&i32> = None;
        for spouse in &person.spouses {
            if !spouses_added.contains(spouse) {
                if let Some(prev_spouse) = prev_spouse {
                    edges.push(EdgeRelation::OtherSpouse(person.id, *prev_spouse, *spouse));
                } else {
                    edges.push(EdgeRelation::Spouse(person.id, *spouse));
                }
            }

            spouses_added.insert(person.id);
            prev_spouse = Some(spouse);
        }
        if let Some(first_parent) = person.parents.first() {
            edges.push(EdgeRelation::Child(*first_parent, person.id));
        }
    }

    let mut nodes: Vec<i32> = node_details.iter().copied().collect();
    // Sort nodes so that children are in the right order, from oldest to youngest
    nodes.sort_by_key(|id| {
        if
            let Some(person_data) = person_map.get(id) &&
            let Some(birth_event) = person_data.events.get("birth") &&
            let Some(birth_detail) = birth_event.first()
        {
            (Reverse(birth_detail.date), *id)
        } else {
            (Reverse(FlexibleDate::MAX), *id)
        }
    });

    let dot = get_dot(&nodes, &edges, render_config)?;

    let content = dot_to_json(&dot).await;
    let graphviz_results = parse_graphviz_object(&content);

    let person_map = rotate_persons(&graphviz_results.persons_node);
    let edges = rotate_edges(graphviz_results.edges);

    Ok(CalculatedFamilyTree {
        persons_coords: person_map,
        persons_edges_coords: edges,
    })
}
