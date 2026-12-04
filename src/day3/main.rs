use std::{collections::HashMap, fs};

fn main() {
    // travels along the rainbow
    // because you start on r

    let file_path = "./src/day3/input.txt";
    let input = fs::read_to_string(file_path).expect("Should have read file");
    println!("{}", input);

    let mut trees: Vec<Vec<char>> = vec![];
    let lines: Vec<&str> = input.split("\n").collect();
    for line in lines {
        if line != "" {
            trees.push(line.chars().collect());
        }
    }

    // check each diagonal
    let mut squares = 0;
    let width: i32 = trees.len() as i32;
    for i in 0..width {
        let height = trees[i as usize].len() as i32;
        for j in 0..height {
            let c = trees[i as usize][j as usize];
            if c != '#' {
                continue;
            }

            // Second part, we start at an adjacent side
            // i.e
            // * # * #
            // * * * *
            // then we check every space to the right and down or adjacent
            // x > i, y >= j
            // then we complete the square like so
            // i, j initial
            // i + x, j + y based on which square we choose
            // i + x - y, j + y + x
            // i - y, j + x
            for c1_x in (i + 1)..width {
                for c1_y in j..height {
                    let x = c1_x - i;
                    let y = c1_y - j;
                    let check_1 = (i + x, j + y);
                    let check_2 = (i + x - y, j + y + x);
                    let check_3 = (i - y, j + x);
                    println!(
                        "at {:?} checking 1. {:?}, 2. {:?}, 3. {:?}",
                        (i, j),
                        check_1,
                        check_2,
                        check_3
                    );

                    if check_1.0 < 0
                        || check_1.1 < 0
                        || check_2.0 < 0
                        || check_2.1 < 0
                        || check_3.0 < 0
                        || check_3.1 < 0
                    {
                        continue;
                    }
                    if check_1.0 >= width || check_1.1 >= height {
                        continue;
                    }
                    if check_2.0 >= width || check_2.1 >= height {
                        continue;
                    }
                    if check_3.0 >= width || check_3.1 >= height {
                        continue;
                    }
                    let t1 = trees[check_1.0 as usize][check_1.1 as usize];
                    let t2 = trees[check_2.0 as usize][check_2.1 as usize];
                    let t3 = trees[check_3.0 as usize][check_3.1 as usize];
                    if t1 == '#' && t2 == '#' && t3 == '#' {
                        println!("YES");
                        squares += 1;
                    }
                }
            }

            // First part check the diagonals
            //             let mut check_x = i + 1;
            //             let mut check_y = j + 1;
            //             while check_x < width && check_y < height {
            //                 let check = trees[check_x][check_y];
            //                 let check_2 = trees[check_x][j];
            //                 let check_3 = trees[i][check_y];
            //                 if check == '#' && check_2 == '#' && check_3 == '#' {
            //                     squares += 1;
            //                 }
            //
            //                 check_x += 1;
            //                 check_y += 1;
            //             }
        }
    }

    println!("{}", squares);
}
