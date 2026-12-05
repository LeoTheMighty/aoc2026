use core::error;
use std::{collections::HashMap, fs, panic};

fn main() {
    // travels along the rainbow
    // because you start on r
    let eligible_colors = vec!['r', 'o', 'y', 'g', 'b', 'v'];

    let file_path = "./src/day4/input.txt";
    let mut program = fs::read_to_string(file_path).expect("Should have read file");
    program = program.replace("\n", "");
    let lines = program.split("\n");

    let mut total_instructions = 0;
    for line in lines {
        if line == "" {
            continue;
        }
        println!("{}", line);

        // Will be a barcode like ??y?b?g
        // to find the least number for a repeating sequence
        // For N we can have a list [?, ?, ?, ...]
        // Everytime we go through we put one onto the list
        // If there is a conflict we go to N + 1
        let mut instruction_length = 1;
        loop {
            // init with ?'s
            let mut instructions = vec![];
            for _ in 0..instruction_length {
                instructions.push('?');
            }

            let mut failed = false;
            for (i, char) in line.chars().into_iter().enumerate() {
                // Keep looping through
                let instruction_index = i % instruction_length;
                let instruction = instructions[instruction_index];
                if char != '?' {
                    if instruction != '?' && char != instruction {
                        println!("{:?}", instructions);
                        failed = true;
                        break;
                    } else {
                        instructions[instruction_index] = char;
                    }
                }
            }

            if failed {
                instruction_length += 1;
                if instruction_length > line.len() {
                    panic!("too long");
                }
            } else {
                total_instructions += instruction_length;
                break;
            }
        }
    }

    println!("{}", total_instructions);
}
