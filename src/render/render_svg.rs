use svg::{ Node, node::element };
use wasm_bindgen::{ prelude::wasm_bindgen };
use std::collections::{ HashMap, HashSet };

use crate::{
    render::{
        resources::{ Edge, RenderConfig, SVG_RENDERER },
        svg::renderer::Renderer,
        tree_logic::{
            path_operation::{ SelectedFamilyTree, get_add_familytree_from, get_selected_persons },
            tree_layout::get_family_tree,
        },
    },
    resources::{ Person, PersonForRender, SERVER_CONNECTION },
};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window)]
    fn initializePanzoom(svg_container_id: &str);

    #[wasm_bindgen(js_namespace = window)]
    fn attachSvgEventListeners();
}

const SVG_PARENT_ID: &str = "familytree-container";

// ["#f4f1de","#e07a5f","#3d405b","#81b29a","#f2cc8f"]
// ["#E26D8A", "#5DADE2", "#E0E0E0", "#1e1e1e"]
// ["#E26D8A", "#5DADE2", "#E0E0E0", "#282828"]
// ["#F4A896", "#66BFA6", "#444B54"", "#f5f7fa"]

fn get_reduce_icon() -> element::Symbol {
    element::Symbol
        ::new()
        .set("id", "reduce_icon")
        .set("viewBox", "0 -960 960 960")
        .add(
            element::Path
                ::new()
                .set(
                    "d",
                    "M480-31q-72 0-122.5-50.5T307-204q0-55 31-98.5t79-62.5v-52H293q-53 0-89.5-36.5T167-543v-40h-37q-26 0-44.5-18.5T67-646v-200q0-26 18.5-44.5T130-909h200q26 0 44.5 18.5T393-846v200q0 26-18.5 44.5T330-583h-37v40h374v-52q-48-19-79-62.5T557-756q0-72 50.5-122.5T730-929q72 0 122.5 50.5T903-756q0 55-31 98.5T793-595v52q0 53-36.5 89.5T667-417H543v52q48 19 79 62.5t31 98.5q0 72-50.5 122.5T480-31Z"
                )
        )
}

fn get_add_icon() -> element::Symbol {
    element::Symbol
        ::new()
        .set("id", "add_icon")
        .set("viewBox", "0 -960 960 960")
        .add(
            element::Path
                ::new()
                .set(
                    "d",
                    "M738-553h-60q-22 0-37.5-14.8T625-605.5q0-22.9 14.8-38.2Q654.6-659 678-659h60v-59q0-22 14.8-37.5t37.7-15.5q22.9 0 38.2 14.8Q844-741.4 844-718v59h59q22 0 37.5 15.5T956-606q0 23.4-14.8 38.2Q926.4-553 903-553h-59v60q0 22-15.5 37.5T791-440q-23.4 0-38.2-15.5Q738-471 738-493v-60Zm-374.84 51Q278-502 219.5-561T161-704.5q0-84.5 58.34-142.5t143.5-58q85.16 0 143.66 57.89T565-704q0 84-58.34 143t-143.5 59ZM-3-222v-23q0-46.77 23.6-84.61Q44.2-367.45 84-387q66-34 136.27-51 70.26-17 142.54-17Q437-455 507-438t135 50q39.8 19.4 63.4 56.97Q729-293.47 729-245v23q0 58.4-39.5 97.2Q650-86 593-86H133q-57 0-96.5-38.8T-3-222Z"
                )
        )
}

fn get_cancel_icon() -> element::Symbol {
    element::Symbol
        ::new()
        .set("id", "cancel_icon")
        .set("viewBox", "0 -960 960 960")
        .add(
            element::Path
                ::new()
                .set(
                    "d",
                    "m346-272 134-134 134 134 74-74-134-134 134-134-74-74-134 134-134-134-74 74 134 134-134 134 74 74ZM480-34q-92.64 0-174.47-34.6-81.82-34.61-142.07-94.86T68.6-305.53Q34-387.36 34-480q0-92.9 34.66-174.45 34.67-81.55 95.02-141.97 60.35-60.41 142.07-95Q387.48-926 480-926q92.89 0 174.43 34.58 81.54 34.59 141.97 95.02 60.43 60.43 95.02 142Q926-572.83 926-479.92q0 92.92-34.58 174.41-34.59 81.48-95 141.83Q736-103.33 654.45-68.66 572.9-34 480-34Z"
                )
        )
}

fn get_image_clip_path() -> element::ClipPath {
    element::ClipPath
        ::new()
        .set("id", "clip-circle")
        .add(
            element::Rectangle
                ::new()
                .set("x", 216 / 2 - 70 / 2)
                .set("y", -5)
                .set("width", 70)
                .set("height", 70)
                .set("rx", 15)
                .set("ry", 15)
        )
}

fn build_svg_person(
    person_map: &HashMap<i32, Person>,
    person_id: i32,
    person_rect: (f32, f32, i32, i32),
    is_reduce: bool,
    person_add_id: Option<i32>,
    main_spouse: Option<&i32>
) -> element::Group {
    let is_in_add_person_interface = person_add_id.is_some();
    let person = person_map.get(&person_id).unwrap();

    let mut person_svg = element::Rectangle
        ::new()
        .set("width", person_rect.2)
        .set("height", person_rect.3)
        .set("rx", 10);

    let class = if person.id >= 0 {
        match person.gender.as_str() {
            "F" => "person female",
            "M" => "person male",
            _ => "person",
        }
    } else {
        "person"
    };

    let max_char = 24;
    let fullname: String = if person.fullname().len() > max_char {
        person
            .fullname()
            .drain(..max_char)
            .collect()
    } else if
        // check if it's not a fictionnal person
        person.id >= 0
    {
        person.fullname()
    } else {
        person.firstname.to_string()
    };

    let mut fullname_text = element::Text
        ::new(&fullname)
        .set("class", "fullname text")
        .set("x", 108)
        .set("y", 80)
        .set("text-anchor", "middle");

    let mut life_span_str_text = element::Text
        ::new(person.life_span_str())
        .set("class", "life-span text")
        .set("x", 108)
        .set("y", 100)
        .set("text-anchor", "middle");

    let image_src = match &person.photo {
        Some(url) => url,
        None => "/static/images/default.png",
    };
    let mut image_element = element::Image
        ::new()
        .set("href", image_src)
        .set("x", 216 / 2 - 70 / 2)
        .set("y", -5)
        .set("width", 70)
        .set("height", 70)
        .set("clip-path", "url(#clip-circle)");

    if person.id >= 0 {
        person_svg = person_svg.set("onclick", "personClick(this);");
        fullname_text = fullname_text.set("onclick", "personClick(this);");
        life_span_str_text = life_span_str_text.set("onclick", "personClick(this);");
        image_element = image_element.set("onclick", "personClick(this);");
    } else if let Some(person_add_id) = person_add_id {
        person_svg = person_svg.set(
            "onclick",
            format!("addPerson(this.parentNode, {});", person_add_id)
        );
        fullname_text = fullname_text.set(
            "onclick",
            format!("addPerson(this.parentNode, {});", person_add_id)
        );
        life_span_str_text = life_span_str_text.set(
            "onclick",
            format!("addPerson(this.parentNode, {});", person_add_id)
        );
        image_element = image_element.set(
            "onclick",
            format!("addPerson(this.parentNode, {});", person_add_id)
        );
    }

    let mut group = element::Group
        ::new()
        .set("id", format!("person-{}", person.id))
        .set("data-id", person.id)
        .set("class", class)
        .set("transform", format!("matrix(1,0,0,1,{},{})", person_rect.0, person_rect.1))
        .set("data-x", person_rect.0)
        .set("data-y", person_rect.1)
        .add(person_svg)
        .add(fullname_text)
        .add(life_span_str_text)
        .add(image_element);

    if is_reduce {
        group = group.add(
            element::Group
                ::new()
                .set("class", "reduce-icon")
                .add(
                    element::Circle
                        ::new()
                        .set("cx", 195)
                        .set("cy", 20)
                        .set("r", 30)
                        .set("fill", "transparent")
                )
                .add(
                    element::Use
                        ::new()
                        .set("x", 216 - 24 - 7)
                        .set("y", 7)
                        .set("width", 24)
                        .set("height", 24)
                        .set("href", "#reduce_icon")
                )
        );
    }

    let server_connection = SERVER_CONNECTION.lock().unwrap();
    if !is_in_add_person_interface && (server_connection.editable || server_connection.demo) {
        if let Some(main_spouse_id) = main_spouse {
            group = group.set("data-mainspouse", *main_spouse_id);
        }

        group = group.add(
            element::Group
                ::new()
                .set("class", "add_icon")
                .add(
                    element::Circle
                        ::new()
                        .set("cx", 20)
                        .set("cy", 20)
                        .set("r", 30)
                        .set("fill", "transparent")
                )
                .add(
                    element::Use
                        ::new()
                        .set("x", 7)
                        .set("y", 7)
                        .set("width", 24)
                        .set("height", 24)
                        .set("href", "#add_icon")
                )
        );
    } else if is_in_add_person_interface && person.id >= 0 {
        group = group.add(
            element::Group
                ::new()
                .set("class", "cancel_icon")
                .add(
                    element::Circle
                        ::new()
                        .set("cx", 20)
                        .set("cy", 20)
                        .set("r", 30)
                        .set("fill", "transparent")
                )
                .add(
                    element::Use
                        ::new()
                        .set("x", 7)
                        .set("y", 7)
                        .set("width", 24)
                        .set("height", 24)
                        .set("href", "#cancel_icon")
                )
        );
    }

    group
}

fn points_polygon_to_string(points: &[(f64, f64)]) -> String {
    points
        .iter()
        .map(|&(x, y)| format!("{},{}", x, y))
        .collect::<Vec<String>>()
        .join(" ")
}

fn points_path_to_string(points: &[(f64, f64)]) -> String {
    if points.is_empty() {
        return String::new();
    }

    let mut path_data = format!("M{},{}", points[0].0, points[0].1);
    path_data.push_str(&format!("C{},{}", points[1].0, points[1].1));
    for &(x, y) in points.iter().skip(2) {
        path_data.push_str(&format!(" {},{}", x, y));
    }
    path_data
}

fn build_svg_edge(edge: &Edge) -> Box<dyn Node> {
    match edge {
        Edge::Cicle((x, y, r)) => {
            Box::new(
                element::Circle::new().set("class", "edge").set("cx", *x).set("cy", *y).set("r", *r)
            )
        }
        Edge::Path(points) => {
            Box::new(
                element::Path::new().set("class", "edge").set("d", points_path_to_string(points))
            )
        }
        Edge::Polygon(points) => {
            Box::new(
                element::Polygon
                    ::new()
                    .set("class", "edge")
                    .set("points", points_polygon_to_string(points))
            )
        }
    }
}

pub async fn render_svg(
    person_map: &HashMap<i32, Person>,
    render_config: &RenderConfig,
    person_add_id: Option<i32>
) {
    let is_in_add_person_interface = person_add_id.is_some();

    let mut person_map_add: HashMap<i32, Person> = if is_in_add_person_interface {
        HashMap::with_capacity(6)
    } else {
        HashMap::new()
    };

    let selected_familytree = if let Some(person_add_id) = person_add_id {
        let add_family_tree = get_add_familytree_from(person_add_id, person_map);

        for person in &add_family_tree {
            person_map_add.insert(person.id, person.clone());
        }

        SelectedFamilyTree {
            reduce_persons: HashSet::new(),
            selected_persons: add_family_tree
                .iter()
                .map(|p| PersonForRender {
                    id: p.id,
                    gender: p.gender.to_string(),
                    parents: p.parents.clone(),
                    spouses: p.spouses.clone(),
                })
                .collect(),
            main_spouses: HashMap::new(),
        }
    } else {
        get_selected_persons(person_map)
    };

    let family_tree = get_family_tree(
        selected_familytree.selected_persons,
        render_config,
        person_map
    ).await.unwrap();

    let mut renderer = SVG_RENDERER.lock().unwrap();

    let renderer_is_none = (*renderer).is_none();

    if renderer_is_none {
        *renderer = Some(Renderer::new(SVG_PARENT_ID).expect("Failed to create renderer!"));
    }

    if let Some(renderer) = renderer.as_mut() {
        if !renderer_is_none {
            renderer.clear().expect("Failed to clear element");
        }

        renderer.add_element(
            element::Definitions
                ::new()
                .add(get_reduce_icon())
                .add(get_add_icon())
                .add(get_cancel_icon())
                .add(get_image_clip_path())
        );

        for (person_id, person_rect) in family_tree.persons_coords {
            let main_spouse;
            if let Some(main_spouse_id) = selected_familytree.main_spouses.get(&person_id) {
                main_spouse = Some(main_spouse_id);
            } else {
                main_spouse = None;
            }

            renderer.add_element(
                build_svg_person(
                    if is_in_add_person_interface {
                        &person_map_add
                    } else {
                        person_map
                    },
                    person_id,
                    person_rect,
                    selected_familytree.reduce_persons.contains(&person_id),
                    person_add_id,
                    main_spouse
                )
            );
        }

        for edge in family_tree.persons_edges_coords {
            let edge = build_svg_edge(&edge);
            renderer.add_element(edge);
        }

        if renderer_is_none {
            renderer.adjust_viewbox_to_window();
        }

        renderer.render().expect("Failed to render svg");
    }

    // Call Javascript Fonction to initialize panzoom
    if renderer_is_none {
        initializePanzoom(SVG_PARENT_ID);
    }

    attachSvgEventListeners();
}
