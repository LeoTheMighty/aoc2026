use std::collections::HashMap;
use std::fs;

// https://researchdatapod.com/how-to-do-bubble-sort-in-rust/
fn bubble_sort<T>(arr: &mut [T], comp_fn: &dyn Fn(&T, &T) -> bool) {
    let mut new_len: usize;
    let mut len = arr.len();

    loop {
        new_len = 0;
        for i in 1..len {
            if comp_fn(&arr[i - 1], &arr[i]) {
                arr.swap(i - 1, i);
                new_len = i;
            }
        }

        if new_len == 0 {
            break;
        }

        len = new_len;
    }
}

fn main() {
    println!("Hello, world!");
    let file_path = "./src/day1/input.txt";
    let contents = fs::read_to_string(file_path).expect("Should have read file");
    let split: Vec<&str> = contents.split("\n").collect();

    let mut common_ids: HashMap<&str, u64> = HashMap::new();
    for line in split {
        if line == "" {
            continue;
        }
        if !common_ids.contains_key(line) {
            common_ids.insert(line, 0);
        }

        common_ids.entry(line).and_modify(|e| *e += 1);
    }

    let mut sorted_ids: Vec<(&str, u64)> = common_ids.into_iter().collect();
    fn comp(entry1: &(&str, u64), entry2: &(&str, u64)) -> bool {
        return entry1.1 > entry2.1;
    }
    bubble_sort::<(&str, u64)>(&mut sorted_ids, &comp);
    println!("{:?}", sorted_ids[0]);
    println!("{:?}", sorted_ids[1]);
    println!("{:?}", sorted_ids[2]);

    let mut mul = 1;
    for i in 0..3 {
        mul *= sorted_ids[i].0.parse::<u64>().unwrap();
    }
    println!("{}", mul);
}
