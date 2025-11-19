mod render;
mod resources;
mod date;
mod stats;

use std::collections::HashMap;
use std::vec;

use deunicode::deunicode;
use serde::Serialize;
use serde_wasm_bindgen::Serializer;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::render::render_svg::render_svg;
use crate::render::resources::{ PARENT_TO_CHILDREN };
use crate::render::tree_logic::path_operation::{
    calc_parent_to_children,
    get_default_path_and_first_person,
    new_path_from,
};

use crate::resources::{
    ServerConnection,
    GlobalConfig,
    Person,
    SERVER_CONNECTION,
    GLOBAL_CONFIG,
    PATH,
    PERSON_MAP,
};
use crate::utils::{ batchUpdatePersons, getData, getNewID, recenterOn };

pub mod utils {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = console)]
        pub fn log(s: &str);

        #[wasm_bindgen(js_namespace = console)]
        pub fn error(s: &str);

        // Recenter svg require js variable
        #[wasm_bindgen(js_namespace = window)]
        pub fn recenterOn(person_id: i32);

        // Server Requests are handled in js
        #[wasm_bindgen(js_namespace = window)]
        pub fn getData();

        #[wasm_bindgen(js_namespace = window)]
        pub fn batchUpdatePersons(
            persons_to_add: JsValue,
            persons_to_modify: JsValue,
            ids_to_delete: JsValue
        );

        #[wasm_bindgen(js_namespace = window)]
        pub async fn getNewID() -> JsValue;

        // Disable edition client side
        #[wasm_bindgen(js_namespace = window)]
        pub fn disableEdition();

        // Translation
        #[wasm_bindgen(js_namespace = window)]
        pub fn translate(key: &str) -> String;

        #[wasm_bindgen(js_namespace = window)]
        pub fn initTranslations(lang: &str);
    }

    #[macro_export]
    macro_rules! console_log {
        ($($t:tt)*) => ($crate::utils::log(&format_args!($($t)*).to_string()));
    }

    #[macro_export]
    macro_rules! console_error {
        ($($t:tt)*) => ($crate::utils::error(&format_args!($($t)*).to_string()));
    }
}

#[wasm_bindgen(start)]
fn run() {
    console_error_panic_hook::set_once();

    if let Some(global_config) = GlobalConfig::load_from_local_storage() {
        *GLOBAL_CONFIG.lock().unwrap() = global_config;
    }
}

const SERIALIZER: Serializer = Serializer::new().serialize_maps_as_objects(true); // To serialize the HashMap of persons
fn batch_update_persons(
    person_to_add: &Vec<Person>,
    persons_to_modify: &[Person],
    ids_to_delete: &Vec<i32>
) {
    if person_to_add.is_empty() && persons_to_modify.is_empty() && ids_to_delete.is_empty() {
        return;
    }

    let mut persons_to_modify = persons_to_modify.to_owned();
    for person in persons_to_modify.iter_mut() {
        person.version -= 1;
    }

    let server_connection = SERVER_CONNECTION.lock().unwrap();

    if !server_connection.editable {
        return;
    }

    let person_to_add_value = person_to_add.serialize(&SERIALIZER).unwrap();
    let persons_to_modify_value = persons_to_modify.serialize(&SERIALIZER).unwrap();
    let ids_to_delete_value = ids_to_delete.serialize(&SERIALIZER).unwrap();

    batchUpdatePersons(person_to_add_value, persons_to_modify_value, ids_to_delete_value);
}

#[wasm_bindgen]
pub fn init_connection(response: JsValue) {
    let response: ServerConnection = serde_wasm_bindgen::from_value(response).unwrap();
    let mut server_connection = SERVER_CONNECTION.lock().unwrap();
    *server_connection = response;

    if server_connection.success {
        server_connection.apply();

        getData();
    } else {
        console_error!("{}", server_connection.error);
    }
}

#[wasm_bindgen]
pub fn represent_data(data: JsValue) {
    let mut persons: Vec<Person> = serde_wasm_bindgen::from_value(data).unwrap();

    if persons.is_empty() {
        persons.push(Person::with_id(1));

        batch_update_persons(&vec![Person::with_id(1)], &[], &vec![]);
    }

    {
        let global_config = GLOBAL_CONFIG.lock().unwrap();

        global_config.apply();
    }

    {
        let mut person_map_global = PERSON_MAP.lock().unwrap();

        *person_map_global = persons
            .iter()
            .map(|p| (p.id, p.clone()))
            .collect();
    }

    let person_map = PERSON_MAP.lock().unwrap().clone();

    let path_results = get_default_path_and_first_person(&person_map).expect(
        "get_default_path_and_first_person is None"
    );

    {
        let mut path = PATH.lock().unwrap();

        *path = path_results;
    }

    spawn_local(async move {
        let render_config = {
            let global_config = GLOBAL_CONFIG.lock().unwrap();
            global_config.render.clone()
        };
        render_svg(&person_map, &render_config, None).await;

        {
            let path = PATH.lock().unwrap();
            recenterOn(path.0);
        }
    });
}

#[wasm_bindgen]
pub fn select_person(id: i32, main_spouse: Option<i32>) {
    let person_map = PERSON_MAP.lock().unwrap().clone();

    let person = person_map.get(&id).unwrap();

    {
        let mut old_path = PATH.lock().unwrap();
        let new_path_from = new_path_from(&person_map, &old_path.2, person);
        *old_path = (id, main_spouse.unwrap_or(-1), new_path_from);
    }

    spawn_local(async move {
        let render_config = {
            let global_config = GLOBAL_CONFIG.lock().unwrap();
            global_config.render.clone()
        };
        render_svg(&person_map, &render_config, None).await;
        recenterOn(id);
    });
}

fn text_transform(text: &str) -> String {
    deunicode(&text.to_lowercase())
        .replace("-", "")
        .replace(" ", "")
        .replace("(", "")
        .replace(")", "")
        .replace(",", "")
}

#[wasm_bindgen]
pub fn search_persons(query: String) -> JsValue {
    let person_map = PERSON_MAP.lock().unwrap();

    let transformed_query = text_transform(&query);

    if transformed_query.is_empty() {
        return JsValue::from(js_sys::Array::new());
    }

    let search_results = person_map
        .iter()
        .filter(|(_, p)| {
            text_transform(&p.firstname).contains(&transformed_query) ||
                text_transform(&p.lastname).contains(&transformed_query) ||
                text_transform(&p.fullname()).contains(&transformed_query)
        })
        .map(|(_, p)|
            serde_wasm_bindgen::to_value(&(p.fullname(), p.life_span_str(), p.id)).unwrap()
        )
        .collect::<js_sys::Array>();

    search_results.into()
}

#[wasm_bindgen]
pub fn get_person(id: i32) -> JsValue {
    let person_map = PERSON_MAP.lock().unwrap();
    if let Some(person) = person_map.get(&id) {
        serde_wasm_bindgen::to_value(person).unwrap()
    } else {
        JsValue::NULL
    }
}

#[wasm_bindgen]
pub fn update_person(person: JsValue) {
    let mut person_map = PERSON_MAP.lock().unwrap();
    let mut person: Person = serde_wasm_bindgen::from_value(person).unwrap();
    let prev_person = person_map.get(&person.id).cloned();

    let mut modified_persons: Vec<Person> = Vec::new();

    person.version += 1;

    modified_persons.push(person.clone());

    person_map.insert(person.id, person.clone());

    if
        let Some(prev_person) = prev_person &&
        (prev_person.parents != person.parents || prev_person.spouses != person.spouses)
    {
        if prev_person.parents != person.parents {
            if person.parents.len() == 2 {
                if
                    let Some(parent) = person_map.get_mut(&person.parents[1]) &&
                    !parent.spouses.contains(&person.parents[0])
                {
                    parent.spouses.push(person.parents[0]);
                    parent.version += 1;
                    modified_persons.push(parent.clone());
                }
                if
                    let Some(other_parent) = person_map.get_mut(&person.parents[0]) &&
                    !other_parent.spouses.contains(&person.parents[1])
                {
                    other_parent.spouses.push(person.parents[1]);
                    other_parent.version += 1;
                    modified_persons.push(other_parent.clone());
                }
            }

            {
                let mut parent_to_children = PARENT_TO_CHILDREN.lock().unwrap();
                *parent_to_children = calc_parent_to_children(&person_map);
            }
        } else if prev_person.spouses != person.spouses {
            for spouse_id in prev_person.spouses.iter() {
                if
                    !person.spouses.contains(spouse_id) &&
                    let Some(spouse) = person_map.get_mut(spouse_id)
                {
                    spouse.spouses.retain(|&spouse_id| spouse_id != person.id);
                    spouse.version += 1;
                    modified_persons.push(spouse.clone());
                }
            }
        }

        drop(person_map);

        select_person(person.id, None);
    }

    batch_update_persons(&vec![], &modified_persons, &vec![]);
}

#[wasm_bindgen]
pub fn has_child_together(a: i32, b: i32) -> bool {
    let person_map = PERSON_MAP.lock().unwrap();
    let parent_to_children = PARENT_TO_CHILDREN.lock().unwrap();

    if let Some(childs_of_a) = parent_to_children.get(&a) {
        for child in childs_of_a {
            if let Some(child) = person_map.get(child) && child.parents.contains(&b) {
                return true;
            }
        }
    }
    false
}

#[wasm_bindgen]
pub async fn add_person_interface(id: i32) {
    let person_map = PERSON_MAP.lock().unwrap().clone();

    let render_config = {
        let global_config = GLOBAL_CONFIG.lock().unwrap();
        global_config.render.clone()
    };

    render_svg(&person_map, &render_config, Some(id)).await;

    recenterOn(id);
}

#[wasm_bindgen]
pub async fn get_new_person(origin_person_id: i32, relation: String) -> JsValue {
    let new_id = {
        let server_connection = SERVER_CONNECTION.lock().unwrap().clone();

        if server_connection.demo {
            let person_map = PERSON_MAP.lock().unwrap();

            let max_id = person_map
                .values()
                .map(|p| p.id)
                .max()
                .unwrap_or(0);
            max_id + 1
        } else {
            getNewID().await.as_f64().expect("Except a valid number") as i32
        }
    };

    let origin_person = {
        let person_map = PERSON_MAP.lock().unwrap();
        person_map.get(&origin_person_id).unwrap().clone()
    };
    let mut new_person = Person::with_id(new_id);

    if &relation == "daughter" || &relation == "mother" {
        new_person.gender = "F".to_string();
    } else {
        new_person.gender = "M".to_string();
    }

    if &relation == "spouse" {
        if origin_person.gender == "M" {
            new_person.gender = "F".to_string();
        } else {
            new_person.gender = "M".to_string();
        }

        if
            origin_person.spouses.is_empty() &&
            let Some(mariages) = origin_person.events.get("marriage") &&
            mariages.len() == 1
        {
            new_person.events.insert("marriage".to_string(), mariages.clone());
        }
    }

    if
        ((&relation == "son" || &relation == "daughter") && origin_person.gender == "M") ||
        &relation == "father"
    {
        new_person.lastname = origin_person.lastname.to_string();
    }

    new_person.country = origin_person.country.to_string();

    serde_wasm_bindgen::to_value(&new_person).unwrap()
}

#[wasm_bindgen]
pub fn add_person(
    origin_person_id: i32,
    relation: String,
    new_person: JsValue,
    main_spouse: Option<i32>
) {
    let new_person: Person = serde_wasm_bindgen::from_value(new_person).unwrap();

    let mut person_map = PERSON_MAP.lock().unwrap();
    let mut modified_persons: Vec<Person> = Vec::new();

    let new_person_id = new_person.id;
    let mut new_person_copy = new_person; // This is already version 0 from Person::with_id

    match relation.as_str() {
        "parent" => {
            let existing_parents = person_map.get(&origin_person_id).unwrap().parents.clone();
            if let Some(&other_parent_id) = existing_parents.first() {
                // Link the parents together
                if
                    let Some(other_parent) = person_map.get_mut(&other_parent_id) &&
                    !other_parent.spouses.contains(&new_person_copy.id)
                {
                    other_parent.version += 1;
                    other_parent.spouses.push(new_person_copy.id);
                    modified_persons.push(other_parent.clone());
                }
                if !new_person_copy.spouses.contains(&other_parent_id) {
                    new_person_copy.spouses.push(other_parent_id);
                }
            }

            if let Some(origin_person) = person_map.get_mut(&origin_person_id) {
                if new_person_copy.gender == "M" {
                    origin_person.parents.push(new_person_copy.id);
                } else {
                    origin_person.parents.insert(0, new_person_copy.id);
                }
                origin_person.version += 1;
                modified_persons.push(origin_person.clone());
            }
        }
        "spouse" => {
            if let Some(origin_person) = person_map.get_mut(&origin_person_id) {
                origin_person.spouses.push(new_person_copy.id);
                origin_person.version += 1;
                modified_persons.push(origin_person.clone());
            }
            new_person_copy.spouses.push(origin_person_id);
        }
        "child" => {
            let origin_person_spouses = if let Some(p) = person_map.get(&origin_person_id) {
                p.spouses.clone()
            } else {
                vec![]
            };

            let origin_person_gender = person_map.get(&origin_person_id).unwrap().gender.clone();

            if origin_person_gender == "M" {
                new_person_copy.parents.push(origin_person_id);
            } else {
                new_person_copy.parents.insert(0, origin_person_id);
            }

            let second_parent_id = if main_spouse.is_some() {
                main_spouse
            } else {
                origin_person_spouses.first().copied()
            };

            if
                let Some(spouse_id) = second_parent_id &&
                let Some(spouse) = person_map.get(&spouse_id)
            {
                if spouse.gender == "M" {
                    new_person_copy.parents.push(spouse.id);
                } else {
                    new_person_copy.parents.insert(0, spouse.id);
                }
            }
        }
        _ => {}
    }

    batch_update_persons(&vec![new_person_copy.clone()], &modified_persons, &vec![]);
    person_map.insert(new_person_copy.id, new_person_copy);

    drop(person_map);

    spawn_local(async move {
        let person_map = PERSON_MAP.lock().unwrap().clone();
        {
            let mut parent_to_children = PARENT_TO_CHILDREN.lock().unwrap();
            *parent_to_children = calc_parent_to_children(&person_map);
        }

        select_person(new_person_id, None);
    });
}

#[wasm_bindgen]
pub fn link_existing_person(a: i32, relation: String, b: i32) {
    let mut person_map = PERSON_MAP.lock().unwrap();

    let mut modified_persons: Vec<Person> = Vec::new();

    match relation.as_str() {
        "spouse" => {
            if let Some(person_a) = person_map.get_mut(&a) && !person_a.spouses.contains(&b) {
                person_a.spouses.push(b);
                person_a.version += 1;

                modified_persons.push(person_a.clone());
            }
            if let Some(person_b) = person_map.get_mut(&b) && !person_b.spouses.contains(&a) {
                person_b.spouses.push(a);
                person_b.version += 1;

                modified_persons.push(person_b.clone());
            }
        }
        "parent" => {
            // b is a new parent for a
            let person_b_gender = person_map.get(&b).map(|p| p.gender.clone());

            if let Some(person_a) = person_map.get_mut(&a) {
                if !person_a.parents.contains(&b) {
                    if let Some(gender) = person_b_gender {
                        if gender == "F" {
                            person_a.parents.insert(0, b);
                        } else {
                            person_a.parents.push(b);
                        }
                    } else {
                        person_a.parents.push(b);
                    }
                    person_a.version += 1;

                    modified_persons.push(person_a.clone());
                }

                // If there's another parent, link them as spouses
                if person_a.parents.len() == 2 {
                    let other_parent_id = if person_a.parents[0] == b {
                        person_a.parents[1]
                    } else {
                        person_a.parents[0]
                    };

                    if
                        let Some(other_parent) = person_map.get_mut(&other_parent_id) &&
                        !other_parent.spouses.contains(&b)
                    {
                        other_parent.spouses.push(b);
                        other_parent.version += 1;

                        modified_persons.push(other_parent.clone());
                    }
                    if
                        let Some(new_parent) = person_map.get_mut(&b) &&
                        !new_parent.spouses.contains(&other_parent_id)
                    {
                        new_parent.version += 1;
                        new_parent.spouses.push(other_parent_id);

                        modified_persons.push(new_parent.clone());
                    }
                }
            }
        }
        _ => {}
    }

    batch_update_persons(&vec![], &modified_persons, &vec![]);

    {
        let mut parent_to_children = PARENT_TO_CHILDREN.lock().unwrap();
        *parent_to_children = calc_parent_to_children(&person_map);
    }

    let person_map_clone = person_map.clone();
    drop(person_map);

    spawn_local(async move {
        let render_config = {
            let global_config = GLOBAL_CONFIG.lock().unwrap();
            global_config.render.clone()
        };
        render_svg(&person_map_clone, &render_config, None).await;
        recenterOn(a);
    });
}

#[wasm_bindgen]
pub fn is_removable(id: i32) -> bool {
    let person_map = PERSON_MAP.lock().unwrap();
    let person = person_map.get(&id).unwrap();

    let has_parents = !person.parents.is_empty();

    let parent_to_children = PARENT_TO_CHILDREN.lock().unwrap();
    let has_children = parent_to_children.get(&id).is_some_and(|children| !children.is_empty());

    let has_spouse = !person.spouses.is_empty();

    !has_parents || (!has_children && !has_spouse)
}

#[wasm_bindgen]
pub fn delete_person(id: i32) {
    if !is_removable(id) {
        console_error!("Unable to delete the person with ID {} because they have family relationships.", id);
        return;
    }

    let mut person_map = PERSON_MAP.lock().unwrap();

    if person_map.remove(&id).is_none() {
        console_error!("Attempted to delete a person with ID {} that does not exist", id);
        return;
    }

    let mut modified_persons: Vec<Person> = Vec::new();

    for (_, person) in person_map.iter_mut() {
        let original_parents_len = person.parents.len();
        let original_spouses_len = person.spouses.len();

        // Remove from parent lists
        person.parents.retain(|&parent_id| parent_id != id);
        // Remove from spouse lists
        person.spouses.retain(|&spouse_id| spouse_id != id);

        // If the person was modified, add them to the list for synchronization
        if
            person.parents.len() != original_parents_len ||
            person.spouses.len() != original_spouses_len
        {
            person.version += 1;
            modified_persons.push(person.clone());
        }
    }

    let mut new_persons = vec![];
    if person_map.is_empty() {
        let new_person = Person::with_id(1);
        new_persons.push(new_person.clone());
        person_map.insert(new_person.id, new_person);
    }

    // Synchronize modified persons with the server
    batch_update_persons(&new_persons, &modified_persons, &vec![id]);

    // Recalculate the children cache
    {
        let mut parent_to_children = PARENT_TO_CHILDREN.lock().unwrap();
        *parent_to_children = calc_parent_to_children(&person_map);
    }

    // Update the path if the deleted person was part of it
    {
        let mut path = PATH.lock().unwrap();
        if path.0 == id {
            if let Some(new_path) = get_default_path_and_first_person(&person_map) {
                *path = new_path;
            }
        } else {
            path.2.retain(|p| p != &id);
        }
    }

    // Redraw the tree
    let person_map_clone = person_map.clone();
    drop(person_map); // Release the Mutex before the async call

    spawn_local(async move {
        let render_config = {
            let global_config = GLOBAL_CONFIG.lock().unwrap();
            global_config.render.clone()
        };
        render_svg(&person_map_clone, &render_config, None).await;

        let new_main_person_id = PATH.lock().unwrap().0;
        recenterOn(new_main_person_id);
    });
}

#[wasm_bindgen]
pub fn get_settings() -> JsValue {
    let global_config = GLOBAL_CONFIG.lock().unwrap();
    serde_wasm_bindgen::to_value(&global_config.clone()).unwrap()
}

#[wasm_bindgen]
pub fn set_settings(settings: JsValue) {
    let mut global_config = GLOBAL_CONFIG.lock().unwrap();
    *global_config = serde_wasm_bindgen::from_value(settings).unwrap();
    global_config.apply();
    global_config.save_to_local_storage();

    spawn_local(async move {
        let person_map = PERSON_MAP.lock().unwrap().clone();
        let render_config = {
            let global_config = GLOBAL_CONFIG.lock().unwrap();
            global_config.render.clone()
        };
        render_svg(&person_map, &render_config, None).await;
    });
}

#[wasm_bindgen]
pub fn reset_settings() {
    let mut global_config = GLOBAL_CONFIG.lock().unwrap();
    *global_config = GlobalConfig::default();
    global_config.render.color.apply();
    global_config.save_to_local_storage();

    spawn_local(async move {
        let person_map = PERSON_MAP.lock().unwrap().clone();
        let render_config = {
            let global_config = GLOBAL_CONFIG.lock().unwrap();
            global_config.render.clone()
        };
        render_svg(&person_map, &render_config, None).await;
    });
}

#[wasm_bindgen]
pub fn get_event_by_cities() -> JsValue {
    let person_map = PERSON_MAP.lock().unwrap();

    let mut city_event_data: HashMap<String, (f64, f64, HashMap<String, i32>)> = HashMap::new();

    for (_, person) in person_map.iter() {
        for (event_type, events) in person.events.iter() {
            for event in events.iter() {
                if let Some(city_name) = &event.place.name && let Some(coord) = &event.place.coord {
                    let entry = city_event_data
                        .entry(city_name.clone())
                        .or_insert_with(|| (coord.latitude, coord.longitude, HashMap::new()));

                    *entry.2.entry(event_type.clone()).or_insert(0) += 1;
                }
            }
        }
    }

    // Convert the HashMap to a Vec of tuples for easier serialization to JS
    let result: Vec<(String, f64, f64, HashMap<String, i32>)> = city_event_data
        .into_iter()
        .map(|(city_name, (lat, lon, event_counts))| (city_name, lat, lon, event_counts))
        .collect();

    serde_wasm_bindgen::to_value(&result).unwrap()
}

#[derive(Serialize)]
struct PersonForTable {
    id: i32,
    fullname: String,
    gender: String,
    life_span: String,
    country: String,
    job: String,
}

#[wasm_bindgen]
pub fn get_persons() -> JsValue {
    let person_map = PERSON_MAP.lock().unwrap();

    let persons: Vec<Person> = person_map.values().cloned().collect();

    let persons_for_table = persons
        .into_iter()
        .map(|p| {
            let fullname = p.fullname();
            let life_span_str = p.life_span_str();

            PersonForTable {
                id: p.id,
                fullname,
                gender: p.gender,
                life_span: life_span_str,
                country: p.country,
                job: p.job,
            }
        })
        .collect::<Vec<PersonForTable>>();

    serde_wasm_bindgen::to_value(&persons_for_table).unwrap()
}
