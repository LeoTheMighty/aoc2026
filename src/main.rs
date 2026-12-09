use std::{collections::HashMap, fs, panic};

// fn oct(num: i32) -> i32 {
//     // octal representaion is
// }

fn parse_coordinates(str: String) -> (i32, i32) {
    let parts: Vec<&str> = str.split(",").collect();
    if parts.len() != 2 {
        panic!("Invalid coordinate");
    }
    let mut x = parts[0].to_string();
    if x.starts_with("+") {
        x = x[1..].to_string();
    }
    let mut y = parts[1].to_string();
    if y.starts_with("+") {
        y = y[1..].to_string();
    }

    return (
        x.parse().expect("Parseable"),
        y.parse().expect("Parsesable"),
    );
}

fn negative_coords(coords: (i32, i32)) -> (i32, i32) {
    return (coords.0 * -1, coords.1 * -1);
}

// instruction_id, coords, id1, id2, # USES it has
type Instruction = (String, (i32, i32), String, String, usize);

fn add_instruction(
    location: String,
    instruction: Instruction,
    location_map: &mut HashMap<String, Vec<Instruction>>,
    instruction_map: &mut HashMap<String, Vec<String>>,
) {
    if !instruction_map.contains_key(&instruction.0) {
        instruction_map.insert(instruction.0.clone(), vec![]);
    }

    instruction_map
        .entry(instruction.0.clone())
        .and_modify(|e| e.push(location.clone()));

    if !location_map.contains_key(&location) {
        location_map.insert(location.clone(), vec![]);
    }

    location_map
        .entry(location.clone())
        .and_modify(|e| e.push(instruction));
}

fn find_instruction(
    location: String,
    location_map: &mut HashMap<String, Vec<Instruction>>,
    instruction_map: &mut HashMap<String, Vec<String>>,
) -> Instruction {
    println!("{}: Searching", location);
    let instructions = location_map.get(&location).expect("Exists");
    let mut instruction = Option::None;
    for inst in instructions {
        // use up 1 use expressions first
        instruction = Option::Some(inst.clone());
        if inst.4 == 1 {
            break;
        }
    }
    let inst = instruction.expect("Panicked at finding instruction");
    println!("{}: Found instruction {:?}", location, inst);
    remove_instruction(inst.0.clone(), location_map, instruction_map);
    return inst;
}

fn remove_instruction(
    instruction_id: String,
    location_map: &mut HashMap<String, Vec<Instruction>>,
    instruction_map: &mut HashMap<String, Vec<String>>,
) {
    // let mut inst_opt: Option<&Instruction> = None;
    // for inst in location_map.get(&location).expect("loc exists") {
    //     if inst.0 == instruction_id {
    //         inst_opt = Option::Some(inst);
    //     }
    // };
    println!("Removing {:?}", instruction_id);
    for location in instruction_map
        .get(&instruction_id)
        .expect("Couldn't find instruction")
    {
        println!("Found related location: {}", location);
        location_map.entry(location.to_string()).and_modify(|e| {
            let mut new_e = vec![];
            for i in e.clone() {
                let mut new_i = i.clone();
                if instruction_id == new_i.0 {
                    // i.4 is now
                    if new_i.4 == 1 {
                        // remove
                        continue;
                    }

                    new_i.4 -= 1;
                }

                new_e.push(new_i);
            }

            *e = new_e;
        });
    }

    // instruction_map.remove(&instruction_id);
}

fn main() {
    let file_path = "./src/day7/input.txt";
    let mut program = fs::read_to_string(file_path).expect("Should have read file");
    // remove \n lol
    program.pop();
    let instructions = program.split("\n");
    // location -> [(instruction_id, (coords), id1, id2)]
    let mut location_map: HashMap<String, Vec<Instruction>> = HashMap::new();
    // instruction_id -> [locations using instruction]
    let mut instruction_map: HashMap<String, Vec<String>> = HashMap::new();
    // The idea here is once you use a instruction (even if backwards) remove all derived instructions
    for instruction in instructions {
        let parts: Vec<&str> = instruction.split(" ").collect();
        let location = parts[0].to_string();
        if parts[1] != "is" {
            panic!("Invalid assumption")
        }
        if parts[2] == "at" {
            let coords = parse_coordinates(parts[3].to_string());
            let instruct = (
                instruction.to_string(),
                coords,
                String::new(),
                String::new(),
                1,
            );
            add_instruction(location, instruct, &mut location_map, &mut instruction_map);
            // location_map.insert(location, (coords, String::new(), String::new()));
        } else if parts[2] == "between" {
            let c1 = parts[3].to_string();
            let c2 = parts[5].to_string();
            let instruct = (
                instruction.to_string(),
                (0, 0),
                parts[3].to_string(),
                parts[5].to_string(),
                2,
            );
            add_instruction(
                location.clone(),
                instruct,
                &mut location_map,
                &mut instruction_map,
            );
            // location_map.insert(
            //     location.clone(),
            //     ((0, 0), parts[3].to_string(), parts[5].to_string()),
            // );

            let c1_inst = (
                instruction.to_string(),
                (1, 1),
                location.to_string(),
                c2.clone(),
                2,
            );
            add_instruction(c1.clone(), c1_inst, &mut location_map, &mut instruction_map);

            let c2_inst = (
                instruction.to_string(),
                (1, 1),
                location.to_string(),
                c1.clone(),
                2,
            );
            add_instruction(c2.clone(), c2_inst, &mut location_map, &mut instruction_map);
        } else {
            // parts[2] should be a coordinate then
            let coords = parse_coordinates(parts[2].to_string());
            let inst = (
                instruction.to_string(),
                coords.clone(),
                parts[4].to_string(),
                String::new(),
                1,
            );
            add_instruction(
                location.clone(),
                inst,
                &mut location_map,
                &mut instruction_map,
            );
            // location_map.insert(
            //     location.clone(),
            //     (coords.clone(), parts[4].to_string(), String::new()),
            // );

            let other = parts[4].to_string();
            let other_inst = (
                instruction.to_string(),
                negative_coords(coords),
                location.clone(),
                String::new(),
                1,
            );
            add_instruction(
                other.clone(),
                other_inst,
                &mut location_map,
                &mut instruction_map,
            );
            // location_map.insert(
            //     other,
            //     (negative_coords(coords), location.clone(), String::new()),
            // );
        }
    }

    fn solve_instruction(
        current: String,
        location_map: &mut HashMap<String, Vec<Instruction>>,
        instruction_map: &mut HashMap<String, Vec<String>>,
    ) -> (i32, i32) {
        let instruction = find_instruction(current.clone(), location_map, instruction_map);
        if (instruction.2 == "" && instruction.3 == "") {
            println!("{}: At {:?}", current, instruction.1);
            return instruction.1;
        } else if (instruction.3 == "") {
            println!("Evaluating: {} (ADD)", current);

            let coordinate =
                solve_instruction(instruction.2.clone(), location_map, instruction_map);

            let add = instruction.1;

            let new_coordinate = (add.0 + coordinate.0, add.1 + coordinate.1);

            println!(
                "{}: Add {:?} to current {:?} = {:?}",
                current, add, coordinate, new_coordinate
            );

            return new_coordinate;
        } else {
            if instruction.1.clone() == (0, 0) {
                println!("Evaluating: {} (HALFWAY)", current);
                let c1 = solve_instruction(instruction.2.clone(), location_map, instruction_map);
                let c2 = solve_instruction(instruction.3.clone(), location_map, instruction_map);
                let halfway = ((c1.0 + c2.0) / 2, (c1.1 + c2.1) / 2);

                println!(
                    "{}: Halfway between {:?} and {:?} = {:?}",
                    current, c1, c2, halfway
                );

                return halfway;
            } else {
                println!("Evaluating: {} (CONTINUE)", current);
                let halfway =
                    solve_instruction(instruction.2.clone(), location_map, instruction_map);
                let endpoint =
                    solve_instruction(instruction.3.clone(), location_map, instruction_map);

                let cont = (2 * halfway.0 - endpoint.0, 2 * halfway.1 - endpoint.1);
                println!(
                    "{}: Continue point. endpoint is {:?} halfway is {:?} = {:?}",
                    current, endpoint, halfway, cont
                );

                return cont;
            }
        }
    }

    println!("{:?}", location_map.get("X"));

    println!(
        "{:?}",
        solve_instruction("X".to_string(), &mut location_map, &mut instruction_map)
    );
}
