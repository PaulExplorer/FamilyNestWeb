use std::collections::HashMap;

use js_sys::Reflect;
use wasm_bindgen::JsValue;
use crate::console_error;

use crate::render::resources::{ RectBox, Edge, GraphvizResults };

fn parse_points(points: &JsValue) -> Result<Vec<(f64, f64)>, String> {
    if points == &JsValue::NULL {
        return Err("points are null in parse_points".to_string());
    }

    let mut results = Vec::new();

    let points_iter = js_sys::try_iter(points).unwrap().unwrap();

    for point in points_iter {
        if let Ok(point) = point {
            let point_array = js_sys::Array::from(&point);

            if point_array.length() == 2 {
                let x = point_array.get(0).as_f64().ok_or("Invalid x coordinate".to_string())?;
                let y = point_array.get(1).as_f64().ok_or("Invalid y coordinate".to_string())?;

                // z is always 0 for 2D points
                results.push((x, y));
            } else {
                return Err("Point array does not have 2 elements".to_string());
            }
        } else {
            return Err("error iterating points in parse_points".to_string());
        }
    }

    Ok(results)
}

enum ObjectResults {
    PersonObject(i32, RectBox),
    EdgeObject(Edge),
}

fn parse_object(
    object: &JsValue,
    corrected_position: &mut HashMap<i32, (f64, f64)>
) -> Result<ObjectResults, String> {
    let name = Reflect::get(object, &JsValue::from_str("name")).unwrap_or(JsValue::NULL);
    if let Some(name) = name.as_string() {
        let name = name.replace("neg_", "-");

        if let Ok(id) = name.parse::<i32>() {
            let draws = Reflect::get(object, &JsValue::from_str("_draw_")).unwrap_or(JsValue::NULL);
            let draws_iter = js_sys::try_iter(&draws).unwrap().unwrap();

            for draw in draws_iter.flatten() {
                let op = Reflect::get(&draw, &JsValue::from_str("op")).unwrap_or(JsValue::NULL);

                if let Some(op) = op.as_string() && &op == "p" {
                    let points = Reflect::get(&draw, &JsValue::from_str("points")).unwrap_or(
                        JsValue::NULL
                    );
                    let parsed_points = parse_points(&points);

                    if let Ok(parsed_points) = parsed_points {
                        let x = parsed_points[1].0;
                        let y = parsed_points[2].1;
                        let width = (parsed_points[0].0 - x).abs();
                        let height = (parsed_points[0].1 - y).abs();

                        return Ok(
                            ObjectResults::PersonObject(id, (
                                x as f32,
                                y as f32,
                                width as i32,
                                height as i32,
                            ))
                        );
                    }
                }
            }
        } else if name.contains("connector") {
            let pos = Reflect::get(object, &JsValue::from_str("pos")).unwrap_or(JsValue::NULL);
            if let Some(pos) = pos.as_string() {
                let parts: Vec<&str> = pos.split(',').collect();
                let x = parts[0].parse::<f64>().map_err(|_| "Invalid x coordinate".to_string())?;
                let y = parts[1].parse::<f64>().map_err(|_| "Invalid y coordinate".to_string())?;

                // Get the value in _draw_ when op="E" then the last element of "rect" array
                let draws = Reflect::get(object, &JsValue::from_str("_draw_")).unwrap_or(
                    JsValue::NULL
                );
                let draws_iter = js_sys::try_iter(&draws).unwrap().unwrap();

                for draw in draws_iter.flatten() {
                    let op_draw = Reflect::get(&draw, &JsValue::from_str("op")).unwrap_or(
                        JsValue::NULL
                    );
                    if let Some(op_draw_str) = op_draw.as_string() && op_draw_str == "E" {
                        let rect_array = Reflect::get(&draw, &JsValue::from_str("rect")).unwrap_or(
                            JsValue::NULL
                        );
                        let rect_js_array = js_sys::Array::from(&rect_array);
                        if rect_js_array.length() >= 4 {
                            let radius = rect_js_array
                                .get(3)
                                .as_f64()
                                .ok_or("Invalid radius coordinate".to_string())?;

                            let gvid = Reflect::get(object, &JsValue::from_str("_gvid")).unwrap_or(
                                JsValue::NULL
                            );

                            if let Some(gvid) = gvid.as_f64() {
                                corrected_position.insert(gvid as i32, (x, y));
                            }

                            return Ok(ObjectResults::EdgeObject(Edge::Cicle((x, y, radius))));
                        }
                    }
                }
            }
        } else {
            return Err("name is not a number or an connector in parse_object".to_string());
        }
    } else {
        return Err("name is not a string in parse_object".to_string());
    }

    Err("No 'p' operation found in _draw_ for this object".to_string())
}

fn parse_draws(draws: &JsValue) -> Result<Vec<Edge>, String> {
    let mut results = Vec::new();
    let draws_iter = js_sys::try_iter(draws).unwrap().unwrap();

    let mut have_to_be_parse = false; // To not parse blank space in double arrow

    for draw in draws_iter {
        if let Ok(draw) = draw {
            let op = Reflect::get(&draw, &JsValue::from_str("op")).unwrap_or(JsValue::NULL);

            if let Some(op) = op.as_string() {
                if &op == "b" && have_to_be_parse {
                    let points = Reflect::get(&draw, &JsValue::from_str("points")).unwrap_or(
                        JsValue::NULL
                    );
                    let parsed_points = parse_points(&points);

                    if let Ok(parsed_points) = parsed_points {
                        results.push(Edge::Path(parsed_points));
                    }

                    have_to_be_parse = false;
                } else if &op == "c" {
                    let color = Reflect::get(&draw, &JsValue::from_str("color")).unwrap_or(
                        JsValue::NULL
                    );

                    if let Some(color) = color.as_string() {
                        if color == "#000000" {
                            have_to_be_parse = true;
                        }
                    } else {
                        return Err("color is not a string in parse_edge".to_string());
                    }
                }
            } else {
                return Err(
                    format!("op is not a string in parse_edge and his type is {:?}", op.js_typeof())
                );
            }
        } else {
            return Err("error iterating draws in parse_edge".to_string());
        }
    }

    Ok(results)
}

fn parse_hdraws(hdraws: &JsValue) -> Result<Vec<Edge>, String> {
    let mut results = Vec::new();
    let hdraws_iter = js_sys::try_iter(hdraws).unwrap().unwrap();

    for hdraw in hdraws_iter {
        if let Ok(hdraw) = hdraw {
            let op = Reflect::get(&hdraw, &JsValue::from_str("op")).unwrap_or(JsValue::NULL);

            if let Some(op) = op.as_string() {
                if &op == "P" {
                    let points = Reflect::get(&hdraw, &JsValue::from_str("points")).unwrap_or(
                        JsValue::NULL
                    );
                    let parsed_points = parse_points(&points);

                    if let Ok(parsed_points) = parsed_points {
                        results.push(Edge::Polygon(parsed_points));
                    }
                }
            } else {
                return Err(
                    format!(
                        "op is not a string in parse_hdraws and his type is {:?}",
                        op.js_typeof()
                    )
                );
            }
        } else {
            return Err("error iterating hdraws in parse_hdraws".to_string());
        }
    }

    Ok(results)
}

enum EdgeType {
    Vertical,
    Horizontal,
    Unknown,
}

fn parse_edge(
    edge: &JsValue,
    corrected_position: &HashMap<i32, (f64, f64)>
) -> Result<Vec<Edge>, String> {
    let mut results = Vec::new();

    let draws = Reflect::get(edge, &JsValue::from_str("_draw_")).unwrap_or(JsValue::NULL);
    let hdraws = Reflect::get(edge, &JsValue::from_str("_hdraw_")).unwrap_or(JsValue::NULL);

    if js_sys::try_iter(&hdraws).is_ok() {
        let parsed_hdraws = parse_hdraws(&hdraws);

        match parsed_hdraws {
            Ok(parsed_hdraws) => {
                results.extend(parsed_hdraws);
            }
            Err(error) => {
                return Err(error);
            }
        }
    }

    let parsed_draws = parse_draws(&draws);
    match parsed_draws {
        Ok(parsed_draws) => {
            for parsed_draw in parsed_draws {
                match parsed_draw {
                    Edge::Path(points) => {
                        // This part is to have all children edge at same y
                        let mut new_points: Vec<(f64, f64)> = Vec::new();
                        let tail = Reflect::get(edge, &JsValue::from_str("tail")).unwrap_or(
                            JsValue::NULL
                        );

                        let is_spouse_edge = points.first().unwrap().0 == points.last().unwrap().0;

                        let edge_type = {
                            if
                                let Some(first_point) = points.first() &&
                                let Some(fourth_point) = points.get(4)
                            {
                                if first_point.0 == fourth_point.0 {
                                    EdgeType::Vertical
                                } else {
                                    EdgeType::Horizontal
                                }
                            } else {
                                EdgeType::Unknown
                            }
                        };

                        if let Some(tail) = tail.as_f64() && !is_spouse_edge {
                            let corrected = corrected_position.get(&(tail as i32));

                            for point in points {
                                match edge_type {
                                    EdgeType::Horizontal => {
                                        if
                                            let Some((_corrected_x, corrected_y)) = corrected &&
                                            (point.1 - corrected_y).abs() < 10.0
                                        {
                                            new_points.push((point.0, *corrected_y));
                                        } else {
                                            new_points.push(point);
                                        }
                                    }
                                    EdgeType::Vertical => {
                                        if
                                            let Some((corrected_x, _corrected_y)) = corrected &&
                                            (point.0 - corrected_x).abs() < 10.0
                                        {
                                            new_points.push((*corrected_x, point.1));
                                        } else {
                                            new_points.push(point);
                                        }
                                    }
                                    EdgeType::Unknown => {
                                        new_points.push(point);
                                    }
                                }
                            }
                        } else {
                            new_points = points;
                        }
                        results.push(Edge::Path(new_points));
                    }
                    _ => {
                        results.push(parsed_draw);
                    }
                }
            }
        }
        Err(error) => {
            return Err(error);
        }
    }

    Ok(results)
}

/// Parses a JsValue representing a Graphviz JSON output into a `GraphvizResults` struct.
///
/// This function extracts node positions (persons_node) and edge paths/polygons from the
/// Graphviz JSON output. It handles special "connector" nodes for layout adjustments
/// and attempts to correct edge paths to align with these connectors.
///
/// # Arguments
///
/// * `obj` - A `JsValue` containing the JSON output from Graphviz.
///
/// # Returns
///
/// A `GraphvizResults` struct containing:
/// - `persons_node`: A HashMap where keys are person IDs (i32) and values are `RectBox`
///   tuples (x, y, width, height) representing the bounding box of each person's node.
/// - `edges`: A Vec of `Edge` enums, representing the paths and polygons of the graph's edges.
///
/// # Errors
///
/// This function logs errors to the console if parsing of individual objects or edges fails,
/// but it attempts to continue processing the rest of the input. It returns a `GraphvizResults`
/// struct even if errors occurred, potentially with incomplete data.
///
/// # Panics
///
/// This function may panic if `js_sys::try_iter` or `Reflect::get` operations fail
/// unexpectedly on valid `JsValue` inputs, indicating a malformed Graphviz JSON structure
/// or an issue with `wasm_bindgen`'s JS interop.
pub fn parse_graphviz_object(obj: &JsValue) -> GraphvizResults {
    let mut persons_node: HashMap<i32, (f32, f32, i32, i32)> = HashMap::new();
    let mut edges: Vec<Edge> = Vec::new();

    // This variable is to make the edge from a connector have the same x or y after rotation
    let mut corrected_position: HashMap<i32, (f64, f64)> = HashMap::new();

    let objects = Reflect::get(obj, &JsValue::from_str("objects")).unwrap_or(JsValue::NULL);
    // Cannot be Null because len(persons) > 1

    // get all person node coordinates
    let iter_object = js_sys::try_iter(&objects).unwrap().unwrap();
    for object in iter_object.flatten() {
        let parsed_object = parse_object(&object, &mut corrected_position);

        match parsed_object {
            Ok(obj) => {
                match obj {
                    ObjectResults::PersonObject(id, pos) => {
                        persons_node.insert(id, pos);
                    }
                    ObjectResults::EdgeObject(parsed_edge) => edges.push(parsed_edge),
                }
            }
            Err(error) => {
                if &error != "name is not a number or an connector in parse_object" {
                    console_error!("Error parsing object: {}", error);
                }
            }
        }
    }

    // get all edges path
    let json_edges = Reflect::get(obj, &JsValue::from_str("edges")).unwrap_or(JsValue::NULL);
    if js_sys::try_iter(&json_edges).is_err() {
        return GraphvizResults {
            persons_node,
            edges,
        };
    }

    let iter_edge = js_sys::try_iter(&json_edges).unwrap().unwrap();
    for edge in iter_edge {
        if let Ok(edge) = edge {
            let parsed_edges = parse_edge(&edge, &corrected_position);

            match parsed_edges {
                Ok(parsed_edges) => {
                    edges.extend(parsed_edges);
                }
                Err(error) => {
                    console_error!("Error parsing edge: {}", error);
                }
            }
        } else {
            continue;
        }
    }

    GraphvizResults {
        persons_node,
        edges,
    }
}
