use std::{array, collections::HashMap, fs, panic};

type datum = u8;
// type Array = [];
fn

fn main() {
    println!("{}", std::isize::MAX);
    let file_path = "./src/day8/input.txt";
    let mut program = fs::read_to_string(file_path).expect("Should have read file");
    // remove \n lol
    program.pop();
    let instructions: Vec<&str> = program.split("\n").collect();
    let seed_str = instructions[0];
    let start_str = instructions[1];
    let length_str = instructions[2];

    let seed: String = seed_str.split(" ").collect::<Vec<&str>>()[1].to_string();
    let start: u128 = start_str.split(" ").collect::<Vec<&str>>()[2]
        .to_string()
        .parse()
        .expect("Start parsed");
    let arr: [u8; 100000010000000];
    let length: u128 = length_str.split(" ").collect::<Vec<&str>>()[2]
        .to_string()
        .parse()
        .expect("length parsed");

    let mut password_str: String = seed.clone();
    let mut i = 0;
    println!("{}", password_str);
    while password_str.len() < (start + length) as usize {
        let mut slice_part: String = password_str[i..i + i + 1].to_string();
        slice_part = slice_part.chars().rev().collect::<String>();
        password_str.push_str(slice_part.as_str());

        println!("{}", password_str);
        i += 1;
    }

    // let password = password_str[start - 1..start + length - 1].to_string();

    // println!("{}", password);
}
