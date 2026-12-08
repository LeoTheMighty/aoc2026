use std::{collections::HashSet, fs, panic};

// fn oct(num: i32) -> i32 {
//     // octal representaion is
// }

fn main() {
    let button_presses = 3;
    let file_path = "./src/day5/input.txt";
    let mut program = fs::read_to_string(file_path).expect("Should have read file");
    // remove \n lol
    program.pop();
    let buttons = program.split(" ");

    let mut parsed_buttons: Vec<(&str, i32, i32)> = vec![];
    for button in buttons {
        // Remove brackets
        if button == "" {
            continue;
        }
        println!("{}", button);

        let just_button: &str = &button[1..button.len() - 1];
        if just_button.starts_with("*") {
            let parts: Vec<&str> = just_button.split("*").collect();
            // first part should be empty
            let num: i32 = parts[1].parse().expect("Was not a number");
            parsed_buttons.push(("*", num, 0));
        } else if just_button.starts_with("/") {
            let parts: Vec<&str> = just_button.split("/").collect();
            // first part should be empty
            println!("{:?}", parts);
            let num: i32 = parts[1].parse().expect("Was not a number");
            parsed_buttons.push(("/", num, 0));
        } else if just_button.starts_with("oct") {
            parsed_buttons.push(("oct", 0, 0));
        } else if just_button.starts_with("bksp") {
            parsed_buttons.push(("bksp", 0, 0));
        } else if just_button.contains("->") {
            let parts: Vec<&str> = just_button.split("->").collect();
            let num1: i32 = parts[0].parse().expect("Was not a number");
            let num2: i32 = parts[1].parse().expect("Was not a number");
            parsed_buttons.push(("->", num1, num2));
        } else {
            let num: i32 = just_button.parse().expect("Was not a number");
            parsed_buttons.push(("+", num, 0));
        }
    }

    println!("{:?}", parsed_buttons);
    const LIMIT: i32 = 9999;
    fn button_results(
        current_value: i32,
        buttons: &Vec<(&str, i32, i32)>,
        visited: &mut HashSet<i32>,
    ) -> HashSet<i32> {
        let mut set = HashSet::new();
        if visited.contains(&current_value) {
            set.insert(current_value);
            return set;
        }
        visited.insert(current_value);

        for button in buttons {
            let mut value = current_value;
            if button.0 == "+" {
                let mut repr = value.to_string();
                repr.push_str(&button.1.to_string());
                value = repr.parse().expect("Append failed");
            } else if button.0 == "*" {
                value = current_value * button.1;
            } else if button.0 == "/" {
                value = current_value / button.1;
            } else if button.0 == "oct" {
                let mut repr = String::new();
                while value > 0 {
                    let remainder = value % 8;
                    value = value / 8;
                    repr = remainder.to_string() + repr.as_str();
                }
                if repr == "" {
                    value = 0;
                } else {
                    value = repr.parse().expect("Octal repr failed");
                }
            } else if button.0 == "bksp" {
                let mut repr = value.to_string();
                repr.pop();
                if repr == "" {
                    value = 0;
                } else {
                    value = repr.parse().expect("BKSP failed");
                }
            } else if button.0 == "->" {
                let mut repr = value.to_string();
                repr = repr.replace(&button.1.to_string(), &button.2.to_string());
                value = repr.parse().expect("-> operation failed");
            }

            if value > LIMIT {
                // This means the button does nothing
                value = current_value;
            }

            set.extend(&button_results(value, &buttons, visited));
        }

        return set;
    }

    let mut visited = HashSet::new();
    let results = button_results(0, &parsed_buttons, &mut visited);
    println!("{:?}", results);

    let mut sum = 0;
    for result in results {
        sum += result;
    }

    println!("{}", sum);

    // breadth first search through all of the combinations of buttons pressed
    //
}
