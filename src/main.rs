use std::{collections::HashMap, fs};

fn main() {
    // travels along the rainbow
    // because you start on r
    let path = "oygbvr";
    let mut next_path = path.to_owned();

    let file_path = "./src/day2/input.txt";
    let program = fs::read_to_string(file_path).expect("Should have read file");
    println!("{}", program);
    let mut program_list: Vec<char> = program.chars().collect();
    let mut program_hashmap: HashMap<char, u16> = HashMap::new();

    // remove newline lol
    program_list.pop();

    println!("{:?}", program_list);
    for c in program_list.clone() {
        if !program_hashmap.contains_key(&c) {
            program_hashmap.insert(c, 0);
        }

        program_hashmap.entry(c).and_modify(|e| *e += 1);
    }

    let mut distance = 0;
    while program_hashmap.len() > 0 {
        let mut try_to_go_here: char;
        loop {
            try_to_go_here = next_path.pop().expect("Next path was empty");

            if program_hashmap.contains_key(&try_to_go_here) {
                program_hashmap
                    .entry(try_to_go_here)
                    .and_modify(|e| *e -= 1);
                if program_hashmap[&try_to_go_here] == 0 {
                    program_hashmap.remove(&try_to_go_here);
                }
                distance += (next_path.len() + 1);
                break;
            }
        }

        let split_index = path
            .rfind(try_to_go_here)
            .expect("Couldn't find char in path");
        let (first_part, second_part): (&str, &str) = path.split_at(split_index + 1);
        let mut new_path = second_part.to_owned();
        new_path.push_str(first_part);
        next_path = new_path;
        println!("new path: \"{:?}\"", next_path.clone());
    }

    // part 1
    //     for waypoint in program_list {
    //         // find where the next char
    //         let split_index = next_path.find(waypoint).expect("Char not in here??");
    //
    //         println!("split index = {}", split_index);
    //
    //         // How far the next one is
    //         distance += split_index + 1;
    //
    //         // then make roygbv -> oygbvr or ygbvro
    //         let (first_part, second_part): (&str, &str) = next_path.split_at(split_index + 1);
    //         let mut new_path = second_part.to_owned();
    //         new_path.push_str(first_part);
    //         next_path = new_path;
    //         println!("new path: \"{:?}\"", next_path.clone());
    //     }

    println!("{}", distance);
}
