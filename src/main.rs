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

fn main() {
    let file_path = "./src/day7/input.txt";
    let mut program = fs::read_to_string(file_path).expect("Should have read file");
    // remove \n lol
    program.pop();
    let instructions = program.split("\n");
    let mut instruction_map: HashMap<String, ((i32, i32), String, String)> = HashMap::new();
    for instruction in instructions {
        let parts: Vec<&str> = instruction.split(" ").collect();
        let location = parts[0].to_string();
        if parts[1] != "is" {
            panic!("Invalid assumption")
        }
        if parts[2] == "at" {
            let coords = parse_coordinates(parts[3].to_string());
            instruction_map.insert(location, (coords, String::new(), String::new()));
        } else if parts[2] == "between" {
            instruction_map.insert(
                location,
                ((0, 0), parts[3].to_string(), parts[5].to_string()),
            );
        } else {
            // parts[2] should be a coordinate then
            let coords = parse_coordinates(parts[2].to_string());
            let other = parts[4].to_string();
            instruction_map.insert(
                location.clone(),
                (coords.clone(), parts[4].to_string(), String::new()),
            );

            if !instruction_map.contains_key(&other) {
                instruction_map.insert(
                    other,
                    (negative_coords(coords), location.clone(), String::new()),
                );
            }
        }
    }

    fn solve_instruction(
        current: String,
        instruction_map: &HashMap<String, ((i32, i32), String, String)>,
    ) -> (i32, i32) {
        println!("Evaluating: {}", current);
        let instruction = instruction_map.get(&current).expect("Exists");
        if (instruction.1 == "" && instruction.2 == "") {
            println!("{}: At {:?}", current, instruction.0);
            return instruction.0;
        } else if (instruction.2 == "") {
            let coordinate = solve_instruction(instruction.1.clone(), instruction_map);

            let add = instruction.0;

            let new_coordinate = (add.0 + coordinate.0, add.1 + coordinate.1);

            println!(
                "{}: Add {:?} to current {:?} = {:?}",
                current, add, coordinate, new_coordinate
            );

            return new_coordinate;
        } else {
            let c1 = solve_instruction(instruction.1.clone(), instruction_map);
            let c2 = solve_instruction(instruction.2.clone(), instruction_map);
            let halfway = ((c1.0 + c2.0) / 2, (c1.1 + c2.1) / 2);

            println!(
                "{}: Halfway between {:?} and {:?} = {:?}",
                current, c1, c2, halfway
            );

            return halfway;
        }
    }

    println!("{:?}", instruction_map.get("X"));

    println!("{:?}", solve_instruction("X".to_string(), &instruction_map));
}
