use std::{ collections::{ HashMap, HashSet, VecDeque }, error::Error as StdError, vec };

use crate::{
    render::resources::PARENT_TO_CHILDREN,
    resources::{ PATH, Person, PersonForRender },
    utils::translate,
};

/// Retrieves all people from the last generation (those who have no children in the given set)
fn get_last_generation(
    person_map: &HashMap<i32, Person>
) -> Result<Vec<Person>, Box<dyn StdError>> {
    let ancestors: HashSet<i32> = person_map
        .iter()
        .flat_map(|(_, p)| &p.parents)
        .copied()
        .collect();

    let last_generation_people: Vec<Person> = person_map
        .iter()
        .filter(|(_, p)| !ancestors.contains(&p.id))
        .map(|(_, p)| (*p).clone())
        .collect();

    Ok(last_generation_people)
}

/// Determines the ancestral path for a given person, prioritizing the parent with further ancestors.
///
/// This function traces the lineage upwards from a `start_person_id` through their parents.
/// If a person has two parents, it attempts to follow the parent who has their own parents defined.
/// If both parents have parents, or neither do, it prioritizes the first parent in the list.
/// The path includes the `start_person_id` and all selected ancestors.
///
/// # Arguments
///
/// * `person_map` - A HashMap containing all `Person` objects, keyed by their `id`.
/// * `start_person_id` - The `id` of the person from whom to start tracing the ancestral path.
///
/// # Returns
///
/// A `Vec<i32>` representing the ancestral path, starting with the `start_person_id`
/// and followed by the IDs of their selected ancestors in ascending order of generation.
pub fn get_single_parent_path(person_map: &HashMap<i32, Person>, start_person_id: i32) -> Vec<i32> {
    let mut path: Vec<i32> = Vec::new();

    let mut current_person_opt = person_map.get(&start_person_id);

    while let Some(current_person) = current_person_opt {
        if current_person.id != -1 {
            path.push(current_person.id);
        }

        let parents: Vec<&Person> = current_person.parents
            .iter()
            .filter_map(|id| person_map.get(id))
            .rev()
            .collect();

        let first_parent = parents.first().copied();
        let second_parent = parents.get(1).copied();

        let next_in_line: Option<&Person>;

        if let Some(p1) = first_parent {
            if !p1.parents.is_empty() {
                next_in_line = Some(p1);
                if let Some(p2) = second_parent {
                    path.push(p2.id);
                }
            } else if let Some(p2) = second_parent {
                if !p2.parents.is_empty() {
                    next_in_line = Some(p2);
                    path.push(p1.id);
                } else {
                    path.push(p1.id);
                    path.push(p2.id);
                    next_in_line = None;
                }
            } else {
                path.push(p1.id);
                next_in_line = None;
            }
        } else {
            next_in_line = None;
        }

        current_person_opt = next_in_line;
    }

    path
}

pub fn get_default_path_and_first_person(
    person_map: &HashMap<i32, Person>
) -> Option<(i32, i32, Vec<i32>)> {
    let mut last_generation: Vec<Person> = match get_last_generation(person_map) {
        Ok(gene) => gene,
        Err(_) => {
            return None;
        }
    };

    last_generation.sort_by_key(|p| p.id);

    last_generation.first().map(|start_person| {
        let path_ids = get_single_parent_path(person_map, start_person.id);

        (start_person.id, -1, path_ids)
    })
}

/// Calculates the path for displaying a family tree, starting from a given person
/// and extending upwards through their ancestors and downwards through their descendants.
///
/// This function is designed to create a focused view of a family tree, centered around
/// a `start_person_id`. It prioritizes a single ancestral line for the `start_person_id`
/// and then expands to include all descendants of that line, as well as spouses of
/// individuals within the path.
///
/// # Arguments
///
/// * `person_map` - A HashMap containing all `Person` objects, keyed by their `id`.
/// * `start_person_id` - The `id` of the person from whom to start building the family tree path.
///
/// # Returns
///
/// A `Vec<i32>` representing the IDs of all persons to be included in the displayed family tree.
/// The order of IDs in the vector is not guaranteed to be meaningful for rendering,
/// but the set of IDs represents the complete selection.
pub fn new_path_from(
    person_map: &HashMap<i32, Person>,
    old_path: &[i32],
    person: &Person
) -> Vec<i32> {
    let base_path_slice = if let Some(index) = old_path.iter().position(|&id| id == person.id) {
        &old_path[..index]
    } else {
        &[]
    };

    let new_ancestry_path = get_single_parent_path(person_map, person.id);

    let mut new_path = Vec::with_capacity(base_path_slice.len() + 1 + new_ancestry_path.len());

    new_path.extend_from_slice(base_path_slice);

    new_path.extend(new_ancestry_path);

    new_path
}

#[derive(Clone, Debug)]
pub struct SelectedFamilyTree {
    pub selected_persons: Vec<PersonForRender>,
    pub reduce_persons: HashSet<i32>,
    pub main_spouses: HashMap<i32, i32>,
}

pub fn calc_parent_to_children(person_map: &HashMap<i32, Person>) -> HashMap<i32, Vec<i32>> {
    let mut parent_to_children: HashMap<i32, Vec<i32>> = HashMap::new();
    for (_id, person) in person_map.iter() {
        for parent_id in &person.parents {
            parent_to_children.entry(*parent_id).or_default().push(person.id);
        }
    }
    parent_to_children
}

pub fn get_selected_persons(person_map: &HashMap<i32, Person>) -> SelectedFamilyTree {
    let (main_person, prev_mainspouse, path) = PATH.lock().unwrap().to_owned();
    let path_hashset: HashSet<i32> = path.iter().cloned().collect();

    let mut parent_to_children = PARENT_TO_CHILDREN.lock().unwrap();
    if parent_to_children.is_empty() {
        *parent_to_children = calc_parent_to_children(person_map);
    }

    let mut family_ids: HashSet<i32> = HashSet::new();
    let mut queue: VecDeque<i32> = path.iter().cloned().collect();
    // Add the initial path to the queue to start the traversal, AND to the final set of IDs.
    for &id in &path {
        family_ids.insert(id);
    }

    // Declare the sets for persons whose connections will be reduced.
    let mut reduce_parent_persons: HashSet<i32> = HashSet::new(); // Persons whose parent links should be removed.
    let mut reduce_children_persons: HashSet<i32> = HashSet::new(); // Persons whose children links should be removed.
    let mut reduce_spouses_persons: HashSet<i32> = HashSet::new(); // Persons whose spouses links should be removed.

    let mut only_one_parent: HashMap<i32, i32> = HashMap::new();

    // Contains the "main" spouses, i.e., the ones whose family lines are expanded.
    let mut main_spouses: HashMap<i32, i32> = HashMap::new();
    for spouse in person_map.get(&main_person).unwrap().spouses.iter() {
        if *spouse == prev_mainspouse {
            main_spouses.insert(main_person, *spouse);
        }

        main_spouses.insert(*spouse, main_person);
        if let Some(spouse) = person_map.get(spouse) {
            if !spouse.parents.is_empty() {
                reduce_parent_persons.insert(spouse.id);
            }

            if spouse.spouses.len() > 1 {
                reduce_spouses_persons.insert(spouse.id);
                for other_spouse in spouse.spouses.iter() {
                    if *other_spouse != main_person {
                        reduce_spouses_persons.insert(*other_spouse);
                    }
                }
            }
        }
    }

    let not_spouse_in_path = person_map
        .get(&main_person)
        .unwrap()
        .spouses.iter()
        .all(|s| !path_hashset.contains(s));

    if let Some(main_childs) = parent_to_children.get(&main_person) {
        for main_child in main_childs.iter() {
            if
                not_spouse_in_path &&
                !main_spouses.contains_key(&main_person) &&
                path_hashset.contains(main_child) &&
                let Some(child) = person_map.get(main_child) &&
                let Some(other_parent) = child.parents.iter().find(|&&p| p != main_person)
            {
                main_spouses.insert(main_person, *other_parent);
            }

            if let Some(main_child) = person_map.get(main_child) {
                for spouse in main_child.spouses.iter() {
                    if
                        let Some(spouse) = person_map.get(spouse) &&
                        !spouse.parents.is_empty() &&
                        !spouse.parents.iter().any(|p| main_child.parents.contains(p))
                    {
                        reduce_parent_persons.insert(spouse.id);
                    }
                }
            }
        }
    }

    // Breadth-First Search (BFS) to find all descendants.
    while let Some(person_id) = queue.pop_front() {
        if let Some(children_ids) = parent_to_children.get(&person_id) {
            let person = person_map.get(&person_id).unwrap(); // We know the person exists in the map.

            for &child_id in children_ids {
                // If the child has another parent not in the path, and that parent is not the first spouse
                // of the current person (meaning it's a remarriage scenario that we want to simplify),
                // then we skip this child to reduce the tree.
                if
                    let Some(child) = person_map.get(&child_id) &&
                    let Some(other_parent) = child.parents.iter().find(|p| **p != person_id)
                {
                    if !path_hashset.contains(other_parent) {
                        let has_to_continue = person.spouses
                            .iter()
                            .any(|s| path_hashset.contains(s));

                        if has_to_continue {
                            // || Some(other_parent) != person.spouses.first() // this appear to be useless and buggy
                            reduce_parent_persons.insert(child_id);
                            continue;
                        }
                    }

                    if let Some(main_spouse) = main_spouses.get(&person_id) {
                        if
                            let Some(main_spouse_of_main_spouse) = main_spouses.get(main_spouse) &&
                            *main_spouse_of_main_spouse != person_id
                        {
                            only_one_parent.insert(child_id, person_id);
                            reduce_spouses_persons.insert(person_id);
                        }

                        if main_spouse != other_parent {
                            reduce_parent_persons.insert(child_id);
                            continue;
                        }
                    } else if
                        let Some(main_spouse_of_other) = main_spouses.get(other_parent) &&
                        *main_spouse_of_other != person_id
                    {
                        only_one_parent.insert(child_id, person_id);
                        reduce_spouses_persons.insert(person_id);
                    } else {
                        main_spouses.insert(person_id, *other_parent);
                        main_spouses.insert(*other_parent, person_id);
                    }
                }

                // Insert the child normally.
                if family_ids.insert(child_id) {
                    if person.id == main_person {
                        queue.push_front(child_id);
                    } else {
                        queue.push_back(child_id);
                    }
                }
            }
        }
    }

    // Combine the family IDs and the spouse IDs into a single final set.
    let mut final_selected_ids = HashSet::with_capacity(family_ids.len() + main_spouses.len());
    for person_id in &family_ids {
        final_selected_ids.insert(*person_id);

        if let Some(person) = person_map.get(person_id) {
            if main_person == *person_id {
                for spouse in &person.spouses {
                    if !main_spouses.contains_key(&main_person) {
                        main_spouses.insert(*person_id, *spouse);
                    }
                    final_selected_ids.insert(*spouse);
                }
            } else if let Some(main_spouse) = main_spouses.get(person_id) {
                final_selected_ids.insert(*main_spouse);
                if person.spouses.len() > 1 {
                    reduce_spouses_persons.insert(*person_id);
                }
            } else if let Some(first_spouse) = person.spouses.first() {
                final_selected_ids.insert(*first_spouse);
            }

            // This is a check for cousin consanguinity
            if person.parents.iter().any(|p| family_ids.contains(p)) {
                for spouse in person.spouses.iter() {
                    if
                        !reduce_parent_persons.contains(person_id) &&
                        let Some(spouse_person) = person_map.get(spouse) &&
                        spouse_person.parents
                            .iter()
                            .any(|p| family_ids.contains(p) && p != &main_person)
                    {
                        reduce_parent_persons.insert(*spouse);

                        for spouse_parent in spouse_person.parents.iter() {
                            reduce_children_persons.insert(*spouse_parent);
                        }
                    }
                }
            }
        }
    }

    // Determine which persons should have their connections "reduced".
    for &person_id in &final_selected_ids {
        let person = person_map.get(&person_id).unwrap(); // We know the person exists in the map.

        // Condition 1: The person is a spouse who was not already in the main family tree.
        let is_spouse_only = !family_ids.contains(&person_id);

        // Condition 2: The person is a "root" of our selection
        // (i.e., none of their parents are in the final selection).
        let is_root = person.parents.iter().all(|p_id| !final_selected_ids.contains(p_id));

        let children_of_person = parent_to_children.get(&person_id);
        let children_not_in_tree = if let Some(children) = children_of_person {
            children.iter().all(|c_id| !final_selected_ids.contains(c_id))
        } else {
            false
        };

        if !person.parents.is_empty() && (is_spouse_only || is_root) {
            reduce_parent_persons.insert(person_id);
        } else if children_not_in_tree {
            reduce_children_persons.insert(person_id);
        }
    }

    // Build the final result.
    let selected_persons = final_selected_ids
        .iter()
        .filter_map(|id| person_map.get(id))
        .map(|person_ref| {
            let mut person = PersonForRender {
                id: person_ref.id,
                gender: person_ref.gender.to_string(),
                parents: person_ref.parents.clone(),
                spouses: person_ref.spouses.clone(),
            };

            if reduce_parent_persons.contains(&person.id) {
                person.parents.clear();
            }
            if let Some(only_one_link_show) = only_one_parent.get(&person.id) {
                person.parents = vec![*only_one_link_show];
                reduce_parent_persons.insert(person.id);
            }

            // Move the main (expanded) spouse to the beginning of the list for rendering purposes.
            if
                let Some(main_spouse) = main_spouses.get(&person.id) &&
                let Some(index) = person.spouses.iter().position(|&r| r == *main_spouse)
            {
                if
                    let Some(main_spouse_of_spouse) = main_spouses.get(main_spouse) &&
                    *main_spouse_of_spouse != person.id
                {
                    reduce_spouses_persons.insert(person.id);
                    person.spouses.clear();
                } else {
                    let element = person.spouses.remove(index);
                    person.spouses.insert(0, element);
                }
            } else if
                let Some(first_spouse) = person.spouses.first() &&
                let Some(main_spouse_of_spouse) = main_spouses.get(first_spouse) &&
                *main_spouse_of_spouse != person.id
            {
                person.spouses.clear();
            }
            // show other spouse only if is the main person
            if person.id != main_person && person.spouses.len() > 1 {
                person.spouses.drain(1..);
                reduce_spouses_persons.insert(person.id);
            }

            person
        })
        .collect();

    let mut reduce_persons = reduce_parent_persons;
    reduce_persons.extend(reduce_children_persons);
    reduce_persons.extend(reduce_spouses_persons);

    SelectedFamilyTree {
        reduce_persons,
        selected_persons,
        main_spouses,
    }
}

/// Return the tree when click on add person
pub fn get_add_familytree_from(
    origin_person_id: i32,
    person_map: &HashMap<i32, Person>
) -> Vec<Person> {
    let origin_person = person_map.get(&origin_person_id).unwrap();

    let mut selected_persons: Vec<Person> = Vec::new();
    let mut origin_person = origin_person.clone();

    let mut mother = Person::with_id(-100);
    mother.gender = "F".to_string();
    mother.firstname = translate("PERSON.RELATIONSHIP.MOTHER");
    let mut father = Person::with_id(-101);
    father.firstname = translate("PERSON.RELATIONSHIP.FATHER");

    if origin_person.parents.len() < 2 {
        if
            let Some((_, other_parent)) = person_map
                .iter()
                .find(|(_, p)| origin_person.parents.contains(&p.id))
        {
            if other_parent.gender == "M" {
                origin_person.parents = vec![mother.id];
                selected_persons.push(mother);
            } else {
                origin_person.parents = vec![father.id];
                selected_persons.push(father);
            }
        } else {
            origin_person.parents = vec![mother.id, father.id];
            mother.spouses = vec![father.id];
            father.spouses = vec![mother.id];

            selected_persons.push(mother);
            selected_persons.push(father);
        }
    }
    origin_person.parents.retain(|p| *p <= -100);

    let mut spouse = Person::with_id(-104);
    spouse.firstname = translate("PERSON.RELATIONSHIP.SPOUSE");
    spouse.gender = (
        match origin_person.gender.as_str() {
            "M" => "F",
            _ => "M",
        }
    ).to_string();

    origin_person.spouses = vec![-104];
    selected_persons.push(spouse);

    let mut son = Person::with_id(-102);
    son.parents.push(origin_person.id);
    son.firstname = translate("PERSON.RELATIONSHIP.SON");

    let mut daughter = Person::with_id(-103);
    daughter.parents.push(origin_person.id);
    daughter.gender = "F".to_string();
    daughter.firstname = translate("PERSON.RELATIONSHIP.DAUGHTER");

    selected_persons.push(son);
    selected_persons.push(daughter);

    selected_persons.insert(0, origin_person);

    selected_persons
}
