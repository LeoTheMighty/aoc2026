use std::{collections::HashMap, collections::HashSet, fs, num, panic};

#[derive(Debug, Clone)]
struct Light {
    id: String,
    neighbors: Vec<String>,
}

fn main() {
    let file_path = "./src/day6/input.txt";
    let mut program = fs::read_to_string(file_path).expect("Should have read file");
    // remove \n lol
    program.pop();
    let light_strings = program.split("\n");

    // Find a random 2-neighbor light (a corner) Choose random one, set aside other
    // Traverse across 3-neighbor lights (edge) until you get to another corner
    // Keep track of the middle node here (N / 2)th node
    // Remove these nodes.
    // Repeat (N / 2) times.
    // Then "middle_node" should have the ID you're looking for.
    //

    fn insert_or_update_light(
        id: String,
        known_neighbors: Vec<String>,
        light_map: &mut HashMap<String, Light>,
    ) {
        if light_map.contains_key(&id) {
            light_map
                .entry(id)
                .and_modify(|light| light.neighbors.extend(known_neighbors));
        } else {
            light_map.insert(
                id.clone(),
                Light {
                    id: id,
                    neighbors: known_neighbors,
                },
            );
        }
    }

    fn remove_light(id: String, light_map: &mut HashMap<String, Light>) {
        let neighbors = light_map.get(&id).expect("id invalid").neighbors.clone();

        for neighbor in neighbors {
            light_map
                .entry(neighbor)
                .and_modify(|light| light.neighbors.retain(|x| !x.eq(&id)));
        }

        light_map.remove(&id);
    }

    fn get_layer(light_map: &HashMap<String, Light>) -> Vec<String> {
        let mut layer: Vec<String> = vec![];
        for node in light_map {
            if node.1.neighbors.len() < 4 {
                layer.push(node.0.to_string());
            }
        }

        return layer;
    }

    fn remove_layer(light_map: &mut HashMap<String, Light>) {
        let layer = get_layer(&light_map);
        for id in layer {
            remove_light(id, light_map);
        }
    }

    fn remove_row(row: Vec<String>, light_map: &mut HashMap<String, Light>) {
        println!("Removing row: {:?}", row);
        for id in row {
            remove_light(id, light_map);
        }
    }

    let mut light_map: HashMap<String, Light> = HashMap::new();
    for string in light_strings {
        let parts: Vec<&str> = string.split("-").collect();
        let id = parts[0].to_string();
        let mut neighbors: Vec<String> = vec![];
        parts[1]
            .split(",")
            .for_each(|n| neighbors.push(n.to_string()));
        insert_or_update_light(id.clone(), neighbors.clone(), &mut light_map);

        for neighbor in neighbors {
            insert_or_update_light(neighbor, vec![id.clone()], &mut light_map);
        }
    }

    println!("{}", light_map.len());

    fn random_corner_and_neighbors(light_map: &HashMap<String, Light>) -> (String, String, String) {
        for entry in light_map {
            if entry.1.neighbors.len() == 2 {
                let n1 = entry.1.neighbors[0].to_string();
                let n2 = entry.1.neighbors[1].to_string();
                return (entry.0.to_string(), n1, n2);
            }
        }

        panic!("No corner??");
    }

    fn num_neighbors(id: String, light_map: &HashMap<String, Light>) -> usize {
        return light_map
            .get(&id)
            .expect("Failed to get num neighbors")
            .neighbors
            .len();
    }

    let mut light_grid: Vec<Vec<String>> = vec![];

    // Find random 2 node
    let (corner, row_neighbor, next_corner) = random_corner_and_neighbors(&light_map);
    let mut row = vec![corner.clone(), row_neighbor.clone()];
    let mut next_row = vec![next_corner.clone()];
    let mut previous = corner.clone();
    let mut current = row_neighbor.clone();

    let n = usize::isqrt(light_map.len());
    let mut i = 0;
    loop {
        println!(
            "Starting row: {:?}, next_row: {:?}, current: {:?}",
            row, next_row, current
        );
        // Builds row and next_row
        // Assumes corner, corner_neighbor and next_corner as in the row and next_row
        // and Current is next to the corner
        loop {
            let light = light_map.get(&current.to_string()).expect("invalid id");
            let mut opposite_corner_previous_option: Option<String> = None;
            let mut opposite_corner_option: Option<String> = None;
            for neighbor in light.neighbors.clone() {
                if neighbor == previous {
                    continue;
                }

                let num = num_neighbors(neighbor.clone(), &light_map);

                // As we collect the grid, if we see 2, it's the opposite corner
                // We will do this last for any ordering isues
                if num == 2 {
                    println!("Found opposite corner: {}", neighbor);
                    opposite_corner_previous_option = Option::Some(light.id.clone());
                    opposite_corner_option = Option::Some(neighbor.clone());
                }

                // As we collect, we see a 3, it's the same edge, add it then it becomes next
                if num == 3 {
                    println!("Found edge: {}", neighbor);
                    row.push(neighbor.clone());
                    current = neighbor.clone();
                }

                // As we collect, we see a 4, it's the next row
                if num == 4 {
                    println!("Found middle: {}", neighbor);
                    next_row.push(neighbor.clone());
                }
            }

            previous = light.id.clone();

            if opposite_corner_option.is_some() {
                let opposite_corner = opposite_corner_option.expect("Exists");
                let opposite_corner_previous = opposite_corner_previous_option.expect("Exists");
                row.push(opposite_corner.clone());

                // Importantly, we need to fetch the other neighbor to fill up the "next_row"
                let opposite_corner_light = light_map
                    .get(&opposite_corner)
                    .expect("opposite corner does not exist");
                for corner_neighbor in opposite_corner_light.neighbors.clone() {
                    if corner_neighbor != opposite_corner_previous {
                        next_row.push(corner_neighbor.clone());
                    }
                }

                break;
            }
        }

        light_grid.push(row.clone());

        println!("Normal remove row");
        remove_row(row, &mut light_map);

        // New corner
        current = next_row[0].clone();
        let current_neighbor = next_row[1].clone();
        let corner_light = light_map.get(&current).expect("Next corner invalid id");
        let mut next_row_current: Option<String> = Option::None;
        for neighbor in corner_light.neighbors.clone() {
            if neighbor != current_neighbor {
                next_row_current = Option::Some(neighbor);
            }
        }

        // This means we're at the second to last row.
        println!(
            "Checking second to last row status for {}",
            next_row_current.clone().expect("exists")
        );
        if i == (n - 3) {
            println!("Starting last row!");
            light_grid.push(next_row.clone());
            remove_row(next_row, &mut light_map);

            // Then simply traverse the last row
            let mut last_row: Vec<String> = vec![];
            let mut current: Option<String> = next_row_current;
            let mut previous: Option<String> = None;
            while current.is_some() {
                last_row.push(current.clone().expect("Exists"));
                println!("Pushing {}", current.clone().expect("Existsin"));

                let light = light_map
                    .get(&current.clone().expect("Exists"))
                    .expect("Should exist");
                let mut next: Option<String> = Option::None;
                for neighbor in light.neighbors.clone() {
                    if previous.is_none() || neighbor != previous.clone().expect("Current exists") {
                        next = Option::Some(neighbor);
                    }
                }

                previous = current;
                current = next;
            }

            light_grid.push(last_row);
            break;
        }

        // Otherwise construct row and next_row
        row = vec![current.clone(), current_neighbor.clone()];
        next_row = vec![next_row_current.expect("next row exists")];
        current = current_neighbor;

        i += 1;
    }

    println!("{:?}", light_grid);

    //     let next_corner_optional: Option<String> = Option::Some(next_corner);
    //     while next_corner_optional.is_some() {
    //         let mut current = next_corner_optional.expect("Next corner");
    //
    //         let corner = light_map
    //             .get(&next_corner_optional)
    //             .expect("Invalid next corner");
    //
    //         let mut row = vec![current];
    //         // loop {
    //         // Build row
    //         // }
    //         light_grid.push(row);
    //     }

    // Fill first row
    //     let mut current = corner;
    //
    //     loop {
    //         let light = light_map.get(&current).expect("invalid id");
    //         for neighbor in light.neighbors {
    //             let num = num_neighbors(neighbor, &light_map);
    //             if num == 2 {
    //                 visited.insert(neighbor.clone());
    //                 next_row.push(neighbor.clone());
    //                 break;
    //             }
    //             if num == 3 {
    //                 current = neighbor.clone();
    //             }
    //         }
    //
    //         visited.insert(current.clone());
    //         next_row.push(current.clone());
    //     }

    // while light_map.len() > 1 {
    //     remove_layer(&mut light_map);
    //     println!("{}", light_map.len());
    // }

    // let mut center_iVd: String = "None".to_string();
    // for entry in light_map {
    //     center_id = entry.0.to_string();
    // }

    // println!("{:?}", center_id);

    // breadth first search through all of the combinations of buttons pressed
    //
}
