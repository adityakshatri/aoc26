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
    let input = input.trim();

    // Count occurrences of each color
    let mut counts = [0u32; 7]; // index 0 unused, 1..=6 for colors
    for c in input.chars() {
        let idx = color_index(c) as usize;
        if idx > 0 {
            counts[idx] += 1;
        }
    }

    // Build list of (color_index, count) and sort by count ascending, then by index ascending
    let mut sorted: Vec<(u32, usize)> = counts
        .iter()
        .enumerate()
        .filter(|&(i, &c)| i > 0 && c > 0)
        .map(|(i, &c)| (c, i))
        .collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    // Expand sorted list into a sequence of colors
    let mut sequence: Vec<char> = Vec::new();
    let idx_to_char = |i: usize| -> char {
        match i {
            1 => 'o',
            2 => 'y',
            3 => 'g',
            4 => 'b',
            5 => 'v',
            6 => 'r',
            _ => '?',
        }
    };
    for &(count, idx) in &sorted {
        for _ in 0..count {
            sequence.push(idx_to_char(idx));
        }
    }

    // Calculate total distance, robot starts at red (index 6)
    let mut distance = 0;
    let mut current = 'r';

    for c in sequence {
        let cur = color_index(current);
        let next = color_index(c);
        let d = (next - cur + 6) % 6;
        distance += if d == 0 { 6 } else { d };
        current = c;
    }

    println!("{}", distance);
}