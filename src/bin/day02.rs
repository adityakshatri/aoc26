use std::io::{self, BufRead};

fn color_index(c: char) -> i32 {
    match c {
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        'r' => 6,
        _ => 0,
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read string");

    let mut distance = 0;
    let mut current = 'r'; // robot starts at a red waypoint

    for c in input.trim().chars() {
        let cur = color_index(current);
        let next = color_index(c);
        let d = (next - cur + 6) % 6;
        distance += if d == 0 { 6 } else { d };
        current = c;
    }

    println!("{}", distance);
}