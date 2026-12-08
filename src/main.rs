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

    fn fill_empty_grid(n: usize) -> Vec<Vec<String>> {
        let mut grid = vec![];
        for _ in 0..n {
            let mut row = vec![];
            for _ in 0..n {
                row.push("".to_string());
            }
            grid.push(row);
        }
        return grid;
    }

    let n = usize::isqrt(light_map.len());
    let mut light_grid: Vec<Vec<String>> = fill_empty_grid(n);

    // Jesus new method now.
    // Start at corner, and we take a whole layer off, but find the next corner
    // x -> x -> x
    // |         |
    // x    O    x
    // |
    // x -> x

    // Find random 2 node
    let (mut corner, mut x_neighbor, mut y_neighbor) = random_corner_and_neighbors(&light_map);
    // Start at the very corner
    let (mut x, mut y) = (0, 0);

    // We'll end at the very last one
    while light_map.len() > 1 {
        // First calculate the next corner
        // Intersection of both neighbors but not the current corner
        let x_neighbors = light_map
            .get(&x_neighbor)
            .expect("X neighbor exists")
            .neighbors
            .clone();
        let y_neighbors = light_map
            .get(&y_neighbor)
            .expect("Y neighbor exists")
            .neighbors
            .clone();
        let mut intersection = x_neighbors.clone();
        intersection = intersection
            .iter()
            .filter(|v| y_neighbors.contains(&v) && **v != corner)
            .filter_map(|v| Option::Some(v.clone()))
            .collect();
        if intersection.len() != 1 {
            panic!("Failed to find next corner");
        }
        let next_corner = intersection[0].clone();

        // Start to fill out grid
        light_grid[x][y] = corner.clone();
        light_grid[x + 1][y] = x_neighbor.clone();
        light_grid[x][y + 1] = y_neighbor.clone();

        // We will find next_x_neighbor and next_y_neighbor here
        let mut next_x_neighbor: String = String::new();
        let mut next_y_neighbor: String = String::new();

        // X traverse
        let mut current_x = x + 1;
        let mut current_id = x_neighbor;
        let mut previous_id = corner.clone();
        let mut opposite_corner = String::new();
        let mut opposite_corner_next = String::new();
        loop {
            let current_light = light_map.get(&current_id).expect("Invalid ID");
            let mut next_id = String::new();
            for neighbor in current_light.neighbors.clone() {
                if neighbor != previous_id {
                    let num = num_neighbors(neighbor.clone(), &light_map);
                    if num == 3 {
                        // edge
                        light_grid[current_x + 1][y] = neighbor.clone();
                        next_id = neighbor;
                    } else if num == 2 {
                        // corner
                        light_grid[current_x + 1][y] = neighbor.clone();
                        opposite_corner = neighbor.clone();
                        for ocn in light_map
                            .get(&neighbor.clone())
                            .expect("OCN")
                            .neighbors
                            .clone()
                        {
                            if ocn != current_id {
                                opposite_corner_next = ocn.clone();
                                light_grid[current_x + 1][y + 1] = ocn.clone();
                            }
                        }
                        if opposite_corner_next == "" {
                            panic!("Didn't find the OCN!!");
                        }
                    } else if next_x_neighbor == "" && num == 4 && neighbor.clone() != next_corner {
                        // The first middle we see will be the x_neighbor
                        next_x_neighbor = neighbor.clone();
                    } else if num == 1 {
                        panic!("Why would this ever happen");
                    }
                }
            }

            if opposite_corner != "" {
                current_x += 1;
                break;
            }

            previous_id = current_id;
            current_id = next_id;
            current_x += 1;
        }

        // X corner traverse
        // Start at current_x, y + 1
        let mut current_y = y + 1;
        previous_id = opposite_corner;
        current_id = opposite_corner_next;
        opposite_corner = String::new();
        loop {
            let current_light = light_map.get(&current_id).expect("Invalid ID");
            let mut next_id = String::new();
            for neighbor in current_light.neighbors.clone() {
                if neighbor != previous_id {
                    let num = num_neighbors(neighbor.clone(), &light_map);
                    if num == 3 {
                        // edge
                        light_grid[current_x][current_y + 1] = neighbor.clone();
                        next_id = neighbor.clone();
                    } else if num == 2 {
                        // corner
                        light_grid[current_x][current_y + 1] = neighbor.clone();
                        opposite_corner = neighbor.clone();
                    } else if num == 1 {
                        panic!("Why would this ever happen");
                    }
                }
            }

            if opposite_corner != "" {
                break;
            }

            previous_id = current_id;
            current_id = next_id;
            current_y += 1;
        }

        // Y traverse
        current_y = y + 1;
        current_id = y_neighbor;
        previous_id = corner;
        opposite_corner = String::new();
        opposite_corner_next = String::new();
        loop {
            let current_light = light_map.get(&current_id).expect("Invalid ID");
            let mut next_id = String::new();
            for neighbor in current_light.neighbors.clone() {
                if neighbor != previous_id {
                    let num = num_neighbors(neighbor.clone(), &light_map);
                    if num == 3 {
                        // edge
                        light_grid[x][current_y + 1] = neighbor.clone();
                        next_id = neighbor.clone();
                    } else if num == 2 {
                        // corner
                        light_grid[x][current_y + 1] = neighbor.clone();
                        opposite_corner = neighbor.clone();
                        for ocn in light_map.get(&neighbor).expect("OCN").neighbors.clone() {
                            if ocn != current_id {
                                opposite_corner_next = ocn.clone();
                                light_grid[x + 1][current_y + 1] = ocn.clone();
                            }
                        }
                        if opposite_corner_next == "" {
                            panic!("Didn't find the OCN!!");
                        }
                    } else if next_y_neighbor == "" && num == 4 && neighbor != next_corner {
                        // The first middle we see will be the y_neighbor
                        next_y_neighbor = neighbor.clone();
                    } else if num == 1 {
                        panic!("Why would this ever happen");
                    }
                }
            }

            if opposite_corner != "" {
                current_y += 1;
                break;
            }

            previous_id = current_id;
            current_id = next_id;
            current_y += 1;
        }

        // Y corner traverse
        // Start at x + 1, current_y
        let mut current_x = x + 1;
        previous_id = opposite_corner;
        current_id = opposite_corner_next;
        opposite_corner = String::new();
        loop {
            let current_light = light_map.get(&current_id).expect("Invalid ID");
            let mut next_id = String::new();
            for neighbor in current_light.neighbors.clone() {
                if neighbor != previous_id {
                    let num = num_neighbors(neighbor.clone(), &light_map);
                    if num == 3 {
                        // edge
                        light_grid[current_x + 1][current_y] = neighbor.clone();
                        next_id = neighbor.clone();
                    } else if num == 2 {
                        // corner
                        light_grid[current_x + 1][current_y] = neighbor.clone();
                        opposite_corner = neighbor.clone();
                    } else if num == 1 {
                        panic!("Why would this ever happen");
                    }
                }
            }

            if opposite_corner != "" {
                break;
            }

            previous_id = current_id;
            current_id = next_id;
            current_x += 1;
        }

        // Have to calculate next x and y neighbors before this
        corner = next_corner;
        x_neighbor = next_x_neighbor;
        y_neighbor = next_y_neighbor;
        x += 1;
        y += 1;

        // Strip a layer before we go back
        remove_layer(&mut light_map);
    }

    // (x, y) should be the very center
    for entry in light_map {
        light_grid[x][y] = entry.0.clone();
    }

    let mut light_coordinate_map: HashMap<String, (usize, usize)> = HashMap::new();
    for i in 0..light_grid.len() {
        let row = light_grid[i].clone();
        for j in 0..row.len() {
            light_coordinate_map.insert(row[j].clone(), (i, j));
        }
    }

    println!("{:?}", light_grid);

    // Real coordinates
    let id_1_coordinates = (47, 30);
    let id_2_coordinates = (29, 59);
    let id_3_coordinates = (56, 35);
    let id_to_find = "2026".to_string();

    // Test coordinates
    // let id_1_coordinates = (11, 20);
    // let id_2_coordinates = (10, 22);
    // let id_3_coordinates = (12, 20);
    // let id_to_find = "7".to_string();

    // Our coordinates
    let from_id_1_coordinates = light_coordinate_map.get("1").expect("Exists");
    let from_id_2_coordinates = light_coordinate_map.get("2").expect("Exists");
    let from_id_3_coordinates = light_coordinate_map.get("3").expect("Exists");
    let from_id_to_find_coordinates = light_coordinate_map.get(&id_to_find).expect("Exists");

    // Need to rotate, flip and transform coordinate system to find the ID's new coordinates
    println!(
        "From 1: {:?} 2: {:?} 3: {:?}",
        from_id_1_coordinates, from_id_2_coordinates, from_id_3_coordinates
    );
    println!(
        "To 1: {:?} 2: {:?} 3: {:?}",
        id_1_coordinates, id_2_coordinates, id_3_coordinates
    );
    println!(
        "From {} {:?}, To ???",
        id_to_find, from_id_to_find_coordinates,
    );

    // https://matherama.com/tutorials/chapter-07-coordinate-geometry-fundamentals/06-transformation-of-axes/
    // Going to try to use this
    //

    // let mut row = vec![corner.clone(), row_neighbor.clone()];
    // let mut next_row = vec![next_corner.clone()];
    // let mut previous = corner.clone();
    // let mut current = row_neighbor.clone();

    //     let mut i = 0;
    //     loop {
    //         println!(
    //             "Starting row: {:?}, next_row: {:?}, current: {:?}",
    //             row, next_row, current
    //         );
    //         // Builds row and next_row
    //         // Assumes corner, corner_neighbor and next_corner as in the row and next_row
    //         // and Current is next to the corner
    //         loop {
    //             let light = light_map.get(&current.to_string()).expect("invalid id");
    //             let mut opposite_corner_previous_option: Option<String> = None;
    //             let mut opposite_corner_option: Option<String> = None;
    //             for neighbor in light.neighbors.clone() {
    //                 if neighbor == previous {
    //                     continue;
    //                 }
    //
    //                 let num = num_neighbors(neighbor.clone(), &light_map);
    //
    //                 // As we collect the grid, if we see 2, it's the opposite corner
    //                 // We will do this last for any ordering isues
    //                 if num == 2 {
    //                     println!("Found opposite corner: {}", neighbor);
    //                     opposite_corner_previous_option = Option::Some(light.id.clone());
    //                     opposite_corner_option = Option::Some(neighbor.clone());
    //                 }
    //
    //                 // As we collect, we see a 3, it's the same edge, add it then it becomes next
    //                 if num == 3 {
    //                     println!("Found edge: {}", neighbor);
    //                     row.push(neighbor.clone());
    //                     current = neighbor.clone();
    //                 }
    //
    //                 // As we collect, we see a 4, it's the next row
    //                 if num == 4 {
    //                     println!("Found middle: {}", neighbor);
    //                     next_row.push(neighbor.clone());
    //                 }
    //             }
    //
    //             previous = light.id.clone();
    //
    //             if opposite_corner_option.is_some() {
    //                 let opposite_corner = opposite_corner_option.expect("Exists");
    //                 let opposite_corner_previous = opposite_corner_previous_option.expect("Exists");
    //                 row.push(opposite_corner.clone());
    //
    //                 // Importantly, we need to fetch the other neighbor to fill up the "next_row"
    //                 let opposite_corner_light = light_map
    //                     .get(&opposite_corner)
    //                     .expect("opposite corner does not exist");
    //                 for corner_neighbor in opposite_corner_light.neighbors.clone() {
    //                     if corner_neighbor != opposite_corner_previous {
    //                         next_row.push(corner_neighbor.clone());
    //                     }
    //                 }
    //
    //                 break;
    //             }
    //         }
    //
    //         light_grid.push(row.clone());
    //
    //         println!("Normal remove row");
    //         remove_row(row, &mut light_map);
    //
    //         // New corner
    //         current = next_row[0].clone();
    //         let current_neighbor = next_row[1].clone();
    //         let corner_light = light_map.get(&current).expect("Next corner invalid id");
    //         let mut next_row_current: Option<String> = Option::None;
    //         for neighbor in corner_light.neighbors.clone() {
    //             if neighbor != current_neighbor {
    //                 next_row_current = Option::Some(neighbor);
    //             }
    //         }
    //
    //         // This means we're at the second to last row.
    //         println!(
    //             "Checking second to last row status for {}",
    //             next_row_current.clone().expect("exists")
    //         );
    //         if i == (n - 3) {
    //             println!("Starting last row!");
    //             light_grid.push(next_row.clone());
    //             remove_row(next_row, &mut light_map);
    //
    //             // Then simply traverse the last row
    //             let mut last_row: Vec<String> = vec![];
    //             let mut current: Option<String> = next_row_current;
    //             let mut previous: Option<String> = None;
    //             while current.is_some() {
    //                 last_row.push(current.clone().expect("Exists"));
    //                 println!("Pushing {}", current.clone().expect("Existsin"));
    //
    //                 let light = light_map
    //                     .get(&current.clone().expect("Exists"))
    //                     .expect("Should exist");
    //                 let mut next: Option<String> = Option::None;
    //                 for neighbor in light.neighbors.clone() {
    //                     if previous.is_none() || neighbor != previous.clone().expect("Current exists") {
    //                         next = Option::Some(neighbor);
    //                     }
    //                 }
    //
    //                 previous = current;
    //                 current = next;
    //             }
    //
    //             light_grid.push(last_row);
    //             break;
    //         }
    //
    //         // Otherwise construct row and next_row
    //         row = vec![current.clone(), current_neighbor.clone()];
    //         next_row = vec![next_row_current.expect("next row exists")];
    //         current = current_neighbor;
    //
    //         i += 1;
    // }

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
