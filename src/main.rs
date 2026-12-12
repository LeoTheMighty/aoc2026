use std::{
    array,
    collections::{HashMap, HashSet},
    fmt::{self, Result},
    fs, panic,
};

type Map = Vec<Vec<char>>;
type Pos = (usize, usize);

struct RobotMap {
    map: Map,
    robots: Vec<Pos>,
    shelters: Vec<Pos>,
}

impl fmt::Debug for RobotMap {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for row in &self.map {
            writeln!(f, "{}", row.iter().collect::<String>());
        }

        return Result::Ok(());
    }
}

fn build_robot_map(map: Map) -> RobotMap {
    let mut robots: Vec<Pos> = vec![];
    let mut shelters: Vec<Pos> = vec![];
    for y in 0..map.len() {
        let row = &map[y];
        for x in 0..row.len() {
            let c = row[x];
            let pos = (x, y);
            if c == '@' {
                robots.push(pos);
            } else if c == 'S' {
                shelters.push(pos);
            }
        }
    }

    return RobotMap {
        map,
        robots,
        shelters,
    };
}

fn get_space(pos: Pos, map: &Map) -> char {
    if pos.1 > map.len() || pos.0 > map[0].len() {
        return '%';
    }

    return map[pos.1][pos.0];
}

fn up(pos: Pos) -> Pos {
    (pos.0, pos.1 - 1)
}
fn down(pos: Pos) -> Pos {
    (pos.0, pos.1 + 1)
}
fn left(pos: Pos) -> Pos {
    (pos.0 - 1, pos.1)
}
fn right(pos: Pos) -> Pos {
    (pos.0 + 1, pos.1)
}

// Pos and then the direction
fn get_possible_next_poses(current: Pos, map: &Map, visited: &HashSet<Pos>) -> Vec<(Pos, char)> {
    let mut poses_and_directions: Vec<(Pos, char)> = vec![];
    let directions = vec![
        (up(current), 'U'),
        (left(current), 'L'),
        (down(current), 'D'),
        (right(current), 'R'),
    ];
    for (pos, direction) in directions {
        // let space = get_space(pos, &map);
        // if current == (7, 1) {
        //     println!("Hmmmm: {:?}", (pos, direction, space));
        // }
        if vec!['.', 'S'].contains(&get_space(pos, &map)) {
            if !visited.contains(&pos) {
                poses_and_directions.push((pos, direction));
            }
        }
    }
    return poses_and_directions;
}

fn breadth_first_search(start: Pos, map: &Map) -> String {
    // Get the next
    let mut queue: Vec<(Pos, String)> = vec![(start, String::new())];
    let mut visited: HashSet<Pos> = HashSet::new();
    while queue.len() > 0 {
        let (current, path) = queue.remove(0);
        if visited.contains(&current) {
            continue;
        }
        // println!("At {:?}", (current, path.clone()));
        visited.insert(current);

        let current_space = get_space(current, &map);
        if current_space == 'S' {
            return path;
        } else if current_space == '@' && current == start {
            // Start, ignore
        } else if current_space != '.' {
            println!("{}", current_space);
            panic!("something has gone wrong");
        }

        let possible = get_possible_next_poses(current, &map, &visited);
        // println!("Possible paths: {:?}", possible);
        for (pos, direction) in possible {
            let mut new_path = path.clone();
            new_path.push(direction);
            queue.push((pos, new_path));
        }
    }

    panic!("Failed to find path there...");
}

fn main() {
    let file_path = "./src/day10/input.txt";
    let program = fs::read_to_string(file_path).expect("Should have read file");
    let lines: Vec<&str> = program.split("\n").collect();
    let mut maps: Vec<RobotMap> = vec![];
    let mut current_map = vec![];
    for line in lines {
        if line == "" {
            maps.push(build_robot_map(current_map));

            current_map = vec![];
        } else {
            current_map.push(line.chars().collect());
        }
    }

    let mut min_instructions = 1;
    for map in maps {
        println!("{:?}", map);
        let mut min_instruction = 0;
        for robot in map.robots {
            let instructions = breadth_first_search(robot, &map.map);
            println!("Robot {:?} found path to shelter: {}", robot, instructions);

            min_instruction += instructions.len();
        }

        println!("Map took {} instructions", min_instruction);
        min_instructions *= min_instruction;
    }

    println!("{}", min_instructions);
}
