use std::collections::{ HashMap };

use serde::Serialize;
use wasm_bindgen::prelude::*;

use crate::{ resources::{ PERSON_MAP, Person } };

#[derive(Serialize)]
struct Stats {
    total_persons: usize,
    top_10_lastname: Vec<(String, i32)>, // type bar
    top_10_firstname: Vec<(String, i32)>, // type bar
    event_types: Vec<(String, i32)>, // type bar
    ages_when_died: Vec<(String, String, i32)>, // type bar with indexAxis: 'y'
    child_per_family: Vec<(i32, i32)>, // type pie
    as_photo: Vec<(bool, i32)>, // type pie
    origin_country: Vec<(String, i32)>, // polarArea
    gender_distribution: Vec<(String, i32)>, // type pie
    with_sources: Vec<(bool, i32)>, // type pie
    life_expectancy_by_century: Vec<(i16, u8)>, // type bar
    birth_months: Vec<(String, i32)>, // type bar
}

fn get_top_10(counts: &HashMap<String, i32>) -> Vec<(String, i32)> {
    let mut sorted_counts: Vec<(String, i32)> = counts
        .iter()
        .map(|(name, count)| (name.clone(), *count))
        .collect();
    sorted_counts.sort_by(|a, b| b.1.cmp(&a.1));
    sorted_counts.into_iter().take(10).collect()
}

fn get_top_5_plus_others(counts: &HashMap<String, i32>) -> Vec<(String, i32)> {
    let mut sorted_counts: Vec<(String, i32)> = counts
        .iter()
        .map(|(name, count)| (name.clone(), *count))
        .collect();
    sorted_counts.sort_by(|a, b| b.1.cmp(&a.1));

    let mut result = sorted_counts.iter().take(5).cloned().collect::<Vec<_>>();
    let others_count = sorted_counts
        .iter()
        .skip(5)
        .map(|(_, count)| count)
        .sum();
    if others_count > 0 {
        result.push(("Autres".to_string(), others_count));
    }
    result
}

fn translate_month(month: u8) -> String {
    match month {
        1 => "DATE.MONTHS.JANUARY".to_string(),
        2 => "DATE.MONTHS.FEBRUARY".to_string(),
        3 => "DATE.MONTHS.MARCH".to_string(),
        4 => "DATE.MONTHS.APRIL".to_string(),
        5 => "DATE.MONTHS.MAY".to_string(),
        6 => "DATE.MONTHS.JUNE".to_string(),
        7 => "DATE.MONTHS.JULY".to_string(),
        8 => "DATE.MONTHS.AUGUST".to_string(),
        9 => "DATE.MONTHS.SEPTEMBER".to_string(),
        10 => "DATE.MONTHS.OCTOBER".to_string(),
        11 => "DATE.MONTHS.NOVEMBER".to_string(),
        12 => "DATE.MONTHS.DECEMBER".to_string(),
        _ => "".to_string(),
    }
}

#[wasm_bindgen]
pub fn get_stats() -> JsValue {
    let persons_map = PERSON_MAP.lock().unwrap();
    let persons: Vec<&Person> = persons_map.values().collect();

    let mut lastname_counts: HashMap<String, i32> = HashMap::new();
    let mut firstname_counts: HashMap<String, i32> = HashMap::new();
    let mut event_type_counts: HashMap<String, i32> = HashMap::new();
    let mut ages_when_died_counts: HashMap<(String, usize), i32> = HashMap::new(); // (gender, decade_index) -> count
    let mut child_per_family_counts: HashMap<i32, i32> = HashMap::new();
    let mut photo_counts: HashMap<bool, i32> = HashMap::new();
    let mut country_counts: HashMap<String, i32> = HashMap::new();
    let mut gender_counts: HashMap<String, i32> = HashMap::new();
    let mut sources_counts: HashMap<bool, i32> = HashMap::new();
    let mut life_expectancy_by_century_data: HashMap<i16, (f32, i32)> = HashMap::new(); // century -> (total_age, count)
    let mut birth_month_counts: HashMap<u8, i32> = HashMap::new();

    photo_counts.insert(false, 0);
    photo_counts.insert(true, 0);

    sources_counts.insert(false, 0);
    sources_counts.insert(true, 0);

    for person in &persons {
        // Lastname
        if !person.lastname.is_empty() {
            *lastname_counts.entry(person.lastname.clone()).or_insert(0) += 1;
        }

        // Firstname
        if !person.firstname.is_empty() {
            *firstname_counts.entry(person.firstname.clone()).or_insert(0) += 1;
        }

        // Event types
        for (event_type, events) in &person.events {
            *event_type_counts.entry(event_type.clone()).or_insert(0) += events.len() as i32;
        }

        // Age at death
        if
            let Some(death_event) = person.events.get("death").and_then(|v| v.first()) &&
            let Some(birth_event) = person.events.get("birth").and_then(|v| v.first()) &&
            death_event.date.year > 0 &&
            birth_event.date.year > 0
        {
            let age = death_event.date.year - birth_event.date.year;
            if age >= 0 {
                let decade_index = ((age as usize) / 10).min(8); // 80+ is the last category
                *ages_when_died_counts
                    .entry((person.gender.clone(), decade_index))
                    .or_insert(0) += 1;

                let century = birth_event.date.year / 100 + 1;
                let entry = life_expectancy_by_century_data.entry(century).or_insert((0.0, 0));
                entry.0 += age as f32;
                entry.1 += 1;
            }
        }

        // Birth months
        if
            let Some(birth_event) = person.events.get("birth").and_then(|v| v.first()) &&
            birth_event.date.month > 0
        {
            *birth_month_counts.entry(birth_event.date.month).or_insert(0) += 1;
        }

        // Photo
        *photo_counts.entry(person.photo.is_some()).or_insert(0) += 1;

        // Country
        if !person.country.is_empty() {
            *country_counts.entry(person.country.clone()).or_insert(0) += 1;
        }

        // Gender
        *gender_counts.entry(person.gender.clone()).or_insert(0) += 1;

        // Sources
        *sources_counts.entry(!person.sources.is_empty()).or_insert(0) += 1;
    }

    // Children per family
    let mut parent_to_children: HashMap<i32, Vec<i32>> = HashMap::new();
    for person in &persons {
        for parent_id in &person.parents {
            parent_to_children.entry(*parent_id).or_default().push(person.id);
        }
    }

    let mut children_per_couple: HashMap<(i32, i32), i32> = HashMap::new();
    for person in &persons {
        if person.parents.len() == 2 {
            let mut parents = person.parents.clone();
            parents.sort();
            *children_per_couple.entry((parents[0], parents[1])).or_insert(0) += 1;
        }
    }

    for &count in children_per_couple.values() {
        *child_per_family_counts.entry(count).or_insert(0) += 1;
    }

    let top_10_lastname = get_top_10(&lastname_counts);
    let top_10_firstname = get_top_10(&firstname_counts);

    let event_types: Vec<(String, i32)> = event_type_counts.into_iter().collect();

    let ages_when_died: Vec<(String, String, i32)> = ages_when_died_counts
        .iter()
        .map(|((gender, decade_index), &count)| {
            let age_range = if *decade_index < 8 {
                format!("{}-{}", decade_index * 10, decade_index * 10 + 9)
            } else {
                "80+".to_string()
            };

            (gender.to_string(), age_range, count)
        })
        .collect();

    let mut child_per_family: Vec<(i32, i32)> = child_per_family_counts.into_iter().collect();
    child_per_family.sort_by_key(|f| f.0);

    let as_photo: Vec<(bool, i32)> = photo_counts.into_iter().collect();

    let origin_country = get_top_5_plus_others(&country_counts);

    let gender_distribution: Vec<(String, i32)> = gender_counts
        .into_iter()
        .map(|(gender, count)| {
            let label = match gender.as_str() {
                "M" => "Homme".to_string(),
                "F" => "Femme".to_string(),
                _ => "Autre".to_string(),
            };
            (label, count)
        })
        .collect();

    let with_sources: Vec<(bool, i32)> = sources_counts.into_iter().collect();

    let mut life_expectancy_by_century: Vec<(i16, u8)> = life_expectancy_by_century_data
        .into_iter()
        .filter(|(_, (_, count))| *count > 10)
        .map(|(century, (total_age, count))| {
            let century_val = century;
            let age = total_age / (count as f32);
            (century_val, age.round() as u8)
        })
        .collect();

    life_expectancy_by_century.sort_by_key(|l| l.0);

    let mut birth_months: Vec<(String, i32)> = birth_month_counts
        .into_iter()
        .map(|(month, count)| (translate_month(month), count))
        .collect();
    birth_months.sort_by_key(|(month_str, _)| {
        [
            "JANUARY",
            "FEBRUARY",
            "MARCH",
            "APRIL",
            "MAY",
            "JUNE",
            "JULY",
            "AUGUST",
            "SEPTEMBER",
            "OCTOBER",
            "NOVEMBER",
            "DECEMBER",
        ]
            .iter()
            .position(|&m| month_str == &format!("DATE.MONTHS.{}", m))
            .unwrap_or(12)
    });

    let stats = Stats {
        total_persons: persons.len(),
        top_10_lastname,
        top_10_firstname,
        event_types,
        ages_when_died,
        child_per_family,
        as_photo,
        origin_country,
        gender_distribution,
        with_sources,
        life_expectancy_by_century,
        birth_months,
    };

    serde_wasm_bindgen::to_value(&stats).unwrap()
}
