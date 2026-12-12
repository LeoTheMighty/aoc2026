use std::{
    array,
    collections::{HashMap, HashSet},
    fs, panic,
};

type Pos = (i32, i32);
type Board = Vec<Vec<char>>;

fn clone_board(board: Board) -> Board {
    let mut new_board = vec![];
    for b in board {
        new_board.push(b.clone());
    }
    return new_board;
}

fn board_total_traces(board: &Board) -> usize {
    let mut board_len = board.len() * board[0].len();
    for row in board {
        for c in row {
            if *c == '#' {
                board_len -= 1;
            }
        }
    }
    return board_len;
}

fn board_equals(b1: &Board, b2: &Board) -> bool {
    if b1.len() != b2.len() {
        panic!("Uhhhh");
    }
    for i in 0..b1.len() {
        let s1 = b1[i].clone().into_iter().collect::<String>();
        let s2 = b2[i].clone().into_iter().collect::<String>();
        if s1 != s2 {
            return false;
        }
    }
    return true;
}

fn print_board(board: &Board) {
    for row in board {
        println!("{}", row.into_iter().collect::<String>());
    }
}

fn is_trace(c: char) -> bool {
    vec!['|', '-', 'F', '7', 'L', 'J', '.'].contains(&c)
}

fn get_trace(pos: Pos, board: &Board) -> char {
    board[pos.1 as usize][pos.0 as usize]
}

fn pos_is_trace(pos: Pos, board: &Board) -> bool {
    if !(pos.0 >= 0 && pos.1 >= 0 && pos.1 < board.len() as i32 && pos.0 < board[0].len() as i32) {
        return false;
    }

    return is_trace(get_trace(pos, board));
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

// can_connect, is_definite
fn trace_val(allowed: Vec<char>, pos: Pos, board: &Board) -> (bool, bool) {
    if pos_is_trace(pos, board) {
        let t = get_trace(pos, board);
        if t == '.' {
            return (true, false);
        }

        if allowed.contains(&t) {
            return (true, true);
        }
    }

    return (false, false);
}
fn up_trace_val(pos: Pos, board: &Board) -> (bool, bool) {
    trace_val(vec!['F', '|', '7'], up(pos), board)
}
fn down_trace_val(pos: Pos, board: &Board) -> (bool, bool) {
    trace_val(vec!['J', '|', 'L'], down(pos), board)
}
fn left_trace_val(pos: Pos, board: &Board) -> (bool, bool) {
    trace_val(vec!['-', 'L', 'F'], left(pos), board)
}
fn right_trace_val(pos: Pos, board: &Board) -> (bool, bool) {
    trace_val(vec!['-', 'J', '7'], right(pos), board)
}

// fn num_neighbor_traces(pos: Pos, board: &Board) -> i32 {
//     let mut traces: i32 = 0;
//     if pos_is_trace(up(pos), board) {
//         traces += 1;
//     }
//     if pos_is_trace(down(pos), board) {
//         traces += 1;
//     }
//     if pos_is_trace(left(pos), board) {
//         traces += 1;
//     }
//     if pos_is_trace(right(pos), board) {
//         traces += 1;
//     }
//     return traces;
// }

fn get_pos_trace(pos: Pos, board: &Board) -> char {
    if get_trace(pos, board) == '#' {
        return '#';
    }

    let up_val = up_trace_val(pos, board);
    let down_val = down_trace_val(pos, board);
    let left_val = left_trace_val(pos, board);
    let right_val = right_trace_val(pos, board);

    let vals: Vec<(bool, bool)> = vec![up_val, down_val, left_val, right_val];
    let mut definite_traces = 0;
    let mut potential_traces = 0;
    for val in vals {
        if val.1 {
            definite_traces += 1;
        } else if val.0 {
            potential_traces += 1;
        }
    }

    if pos == (0, 1) {
        println!("Test {:?}", vec![up_val, down_val, left_val, right_val]);
        println!("Test2 {:?}", vec![definite_traces, potential_traces]);
    }

    let mut is_up = up_val.0;
    let mut is_down = down_val.0;
    let mut is_left = left_val.0;
    let mut is_right = right_val.0;
    if definite_traces == 2 {
        is_up = up_val.1;
        is_down = down_val.1;
        is_left = left_val.1;
        is_right = right_val.1;
    } else if definite_traces + potential_traces != 2 {
        return '.';
    }

    if is_up && is_down {
        return '|';
    }

    if is_left && is_right {
        return '-';
    }

    if is_down && is_right {
        return 'F';
    }

    if is_down && is_left {
        return '7';
    }

    if is_up && is_right {
        return 'L';
    }

    if is_up && is_left {
        return 'J';
    }

    panic!("Huh?");
}

fn get_possible_traces(pos: Pos, board: &Board) -> Vec<char> {
    if get_trace(pos, board) == '#' {
        return vec![];
    }

    let up_val = up_trace_val(pos, board);
    let down_val = down_trace_val(pos, board);
    let left_val = left_trace_val(pos, board);
    let right_val = right_trace_val(pos, board);

    let vals: Vec<(bool, bool)> = vec![up_val, down_val, left_val, right_val];
    let mut definite_traces = 0;
    let mut potential_traces = 0;
    for val in vals {
        if val.1 {
            definite_traces += 1;
        } else if val.0 {
            potential_traces += 1;
        }
    }

    if definite_traces == 2 || definite_traces + potential_traces == 2 {
        return vec![get_pos_trace(pos, board)];
    }

    // if pos == (0, 1) {
    //     println!("Test {:?}", vec![up_val, down_val, left_val, right_val]);
    //     println!("Test2 {:?}", vec![definite_traces, potential_traces]);
    // }

    let is_up = up_val.0;
    let is_def_up = up_val.1;
    let is_down = down_val.0;
    let is_def_down = down_val.1;
    let is_left = left_val.0;
    let is_def_left = left_val.1;
    let is_right = right_val.0;
    let is_def_right = right_val.1;

    let mut possible_traces = vec![];
    if is_up && is_down && !is_def_left && !is_def_right {
        possible_traces.push('|');
    }

    if is_left && is_right && !is_def_up && !is_def_down {
        possible_traces.push('-');
    }

    if is_down && is_right && !is_def_left && !is_def_up {
        possible_traces.push('F');
    }

    if is_down && is_left && !is_def_up && !is_def_right {
        possible_traces.push('7');
    }

    if is_up && is_right && !is_def_down && !is_def_left {
        possible_traces.push('L');
    }

    if is_up && is_left && !is_def_right && !is_def_down {
        possible_traces.push('J');
    }

    return possible_traces;
}

fn board_is_complete(board: &Board) -> bool {
    for row in board {
        for c in row {
            if *c == '.' {
                return false;
            }
        }
    }
    return true;
}

fn board_is_one_loop(board: &Board) -> bool {
    // Walk the entire board, starting at the corner keeping a visited
    // If we hit the visited without being at the corner again, fail
    // print_board(board);
    let mut previous = (0, 0);
    let mut current: Pos = (1, 0);
    let mut visited: HashSet<Pos> = HashSet::new();
    visited.insert(previous);
    while !visited.contains(&current) {
        visited.insert(current);
        let trace = get_trace(current, board);
        let was_left = previous == left(current);
        let was_up = previous == up(current);
        let was_down = previous == down(current);
        let was_right = previous == right(current);
        // println!("prev {:?} curr {:?}", previous, current);
        // println!(
        //     "{} {} {} {} {}",
        //     trace, was_left, was_right, was_up, was_down
        // );
        let mut next = (-1, -1);
        if trace == '|' {
            if was_down {
                next = up(current);
            } else if was_up {
                next = down(current);
            } else {
                panic!("invalid board");
            }
        }
        if trace == '-' {
            if was_left {
                next = right(current);
            } else if was_right {
                next = left(current);
            } else {
                panic!("invalid board");
            }
        }
        if trace == 'F' {
            if was_down {
                next = right(current);
            } else if was_right {
                next = down(current);
            } else {
                panic!("invalid board");
            }
        }
        if trace == '7' {
            if was_down {
                next = left(current);
            } else if was_left {
                next = down(current);
            } else {
                panic!("invalid board");
            }
        }
        if trace == 'L' {
            if was_up {
                next = right(current);
            } else if was_right {
                next = up(current);
            } else {
                panic!("invalid board");
            }
        }
        if trace == 'J' {
            if was_up {
                next = left(current);
            } else if was_left {
                next = up(current);
            } else {
                panic!("invalid board");
            }
        }
        if next == (-1, -1) {
            panic!("Invalid board");
        }

        previous = current;
        current = next;
    }

    return current == (0, 0) && board_total_traces(board) == visited.len();
}

fn char_factor(c: char) -> i32 {
    if c == '|' {
        return 2;
    } else if c == '-' {
        return 3;
    } else if c == 'F' {
        return 5;
    } else if c == '7' {
        return 7;
    } else if c == 'L' {
        return 11;
    } else if c == 'J' {
        return 13;
    }
    panic!("oops");
}

fn get_printing_time(c: char, pos: Pos) -> i32 {
    if c == '#' || c == '.' {
        return 0;
    }

    let pos_factor = 1 + pos.0 * 1000 + pos.1;

    return char_factor(c) as i32 * pos_factor as i32;
}

fn main() {
    let file_path = "./src/day9/input.txt";
    let mut program = fs::read_to_string(file_path).expect("Should have read file");
    // remove \n lol
    program.pop();
    let mut mainboard: Board = vec![];
    for line in program.split("\n") {
        mainboard.push(line.chars().collect());
    }

    // Basically keep doing this until you reach a steady state
    let mut microseconds: i64 = 0;
    let mut previous_board_opt: Option<Board> = Option::None;
    while previous_board_opt.is_none()
        || !board_equals(&mainboard, &previous_board_opt.expect("huh"))
    {
        previous_board_opt = Option::Some(clone_board(mainboard.clone()));
        for i in 0..mainboard.len() as i32 {
            let row = mainboard[i as usize].clone();
            for j in 0..row.len() as i32 {
                let c = row[j as usize];
                if c == '.' {
                    let pos = (j, i);
                    let new_c = get_pos_trace(pos, &mainboard.clone());

                    mainboard[i as usize][j as usize] = new_c;

                    // if c != new_c {
                    //     print_board(&mainboard);
                    //     println!();
                    // }
                }
            }
        }
    }

    // let's actually first create a list of spots to figure out
    let mut undecided_spots: Vec<Pos> = vec![];
    for i in 0..mainboard.len() {
        let row = mainboard[i].clone();
        for j in 0..row.len() {
            if row[j] == '.' {
                undecided_spots.push((j as i32, i as i32));
            }
        }
    }

    // println!("Undecided spots = {:?}", undecided_spots.len());

    // stop when the board is complete
    // Return Option::None if impossible from board
    fn complete_circuit(undecided_spots: Vec<(i32, i32)>, board: Board) -> Option<Board> {
        if board_is_complete(&board) {
            if board_is_one_loop(&board) {
                return Option::Some(board);
            } else {
                return Option::None;
            }
        }
        if undecided_spots.len() == 0 {
            panic!("What happened here??????");
        }

        // I feel like it would be smart to go with only options that have 2 but whateva
        let spot = undecided_spots[0];
        let mut new_undecided_spots = undecided_spots.clone();
        new_undecided_spots.remove(0);
        let possible_traces = get_possible_traces(spot, &board);
        if spot == (1, 1) {
            println!("Possible traces for (1, 1) = {:?}", possible_traces);
        }
        for trace in possible_traces {
            let mut new_board = clone_board(board.clone());
            new_board[spot.1 as usize][spot.0 as usize] = trace;

            let result = complete_circuit(new_undecided_spots.clone(), new_board);
            // If complete, bring it all the way up, else forget it.
            if result.is_some() {
                return result;
            }
        }

        return Option::None;
    }

    fn side_currents(
        front_current: Pos,
        front_previous: Pos,
        back_current: Pos,
        back_previous: Pos,
        front_side: bool,
    ) -> (Pos, Pos) {
        if front_side {
            return (front_current, front_previous);
        } else {
            return (back_current, back_previous);
        }
    }

    // mainboard = complete_circuit(undecided_spots, mainboard).expect("it exists");
    //
    // New strategy, walk the board
    // Probably need to do breadth first search to get the benefits of the double walk
    fn complete_circuit_walk(
        mut front_current: Pos,
        mut front_previous: Pos,
        mut back_current: Pos,
        mut back_previous: Pos,
        visited: HashSet<Pos>,
        board: Board,
    ) -> Option<Board> {
        let mut new_visited = visited.clone();
        let mut front_side = true;
        let (mut current, mut previous) = side_currents(
            front_current,
            front_previous,
            back_current,
            back_previous,
            front_side,
        );
        while !new_visited.contains(&current) {
            // Is complete from before
            let trace = get_trace(current, &board);
            if trace == '#' {
                panic!("Something went wrong with the walk");
            } else if trace == '.' {
                // Don't put in the visited just yet
                // Recurse multiple on the possibilities
                let ts = get_possible_traces(current, &board);
                for t in ts {
                    let mut new_board = clone_board(board.clone());
                    new_board[current.1 as usize][current.0 as usize] = t;

                    // For BFS you shouldn't execute this immediately
                    // but instead put it into a queue I guess
                    let result = complete_circuit_walk(
                        front_current,
                        front_previous,
                        back_current,
                        back_previous,
                        new_visited.clone(),
                        new_board,
                    );
                    // If complete, bring it all the way up, else forget it.
                    if result.is_some() {
                        return result;
                    }
                }

                return Option::None;
            } else if trace != '.' {
                // Just a regular walk segment
                new_visited.insert(current);

                let was_left = previous == left(current);
                let was_up = previous == up(current);
                let was_down = previous == down(current);
                let was_right = previous == right(current);
                let mut next = (-1, -1);
                if trace == '|' {
                    if was_down {
                        next = up(current);
                    } else if was_up {
                        next = down(current);
                    } else {
                        panic!("invalid board");
                    }
                }
                if trace == '-' {
                    if was_left {
                        next = right(current);
                    } else if was_right {
                        next = left(current);
                    } else {
                        panic!("invalid board");
                    }
                }
                if trace == 'F' {
                    if was_down {
                        next = right(current);
                    } else if was_right {
                        next = down(current);
                    } else {
                        panic!("invalid board");
                    }
                }
                if trace == '7' {
                    if was_down {
                        next = left(current);
                    } else if was_left {
                        next = down(current);
                    } else {
                        panic!("invalid board");
                    }
                }
                if trace == 'L' {
                    if was_up {
                        next = right(current);
                    } else if was_right {
                        next = up(current);
                    } else {
                        panic!("invalid board");
                    }
                }
                if trace == 'J' {
                    if was_up {
                        next = left(current);
                    } else if was_left {
                        next = up(current);
                    } else {
                        panic!("invalid board");
                    }
                }
                if next == (-1, -1) {
                    panic!("Invalid board");
                }

                // Flip the direction
                if front_side {
                    front_previous = front_current;
                    front_current = next;

                    current = back_current;
                    previous = back_previous;
                    front_side = false;
                } else {
                    back_previous = back_current;
                    back_current = next;

                    current = front_current;
                    previous = front_previous;
                    front_side = true;
                }
            } else {
                panic!("SOmething went REALLY wrong with the walk");
            }
        }

        if board_total_traces(&board) == new_visited.len() && board_is_complete(&board) {
            return Option::Some(board);
        }

        return Option::None;
    }

    let mut visited: HashSet<Pos> = HashSet::new();
    visited.insert((0, 0));

    // Start walking in both directions
    mainboard = complete_circuit_walk((1, 0), (0, 0), (0, 1), (0, 0), visited, mainboard)
        .expect("Mainboard finished");

    print_board(&mainboard);

    for i in 0..mainboard.len() {
        let row = mainboard[i].clone();
        for j in 0..row.len() {
            let c = row[j];
            microseconds += get_printing_time(c, (j as i32, i as i32)) as i64;
        }
    }

    println!("{}", microseconds);
}
