use std::collections::HashMap;
use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut counts: HashMap<u32, usize> = HashMap::new();

    // 1. Read line-by-line from stdin and count occurrences
    for line in stdin.lock().lines() {
        let line = line.expect("Failed to read line");
        if let Ok(num) = line.trim().parse::<u32>() {
            *counts.entry(num).or_insert(0) += 1;
        }
    }

    // 2. Collect into a vector and sort by frequency (descending),
    // breaking ties by smaller number first
    let mut sorted: Vec<(u32, usize)> = counts.into_iter().collect();
    sorted.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
fea     // 3. Print the top 3 numbers and calculate their product
    println!("Top 3 most common:");
    for (num, count) in sorted.iter().take(3) {
        println!("{} ({} times)", num, count);
    }

    let product: u64 = sorted
        .into_iter()
        .take(3)
        .map(|(num, _count)| num as u64)
        .product();

    println!("Product: {}", product);
}
