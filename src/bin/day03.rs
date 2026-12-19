use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();

    // 1. Read and parse the grid into a 2D vector of bytes (ASCII)
    let grid: Vec<Vec<u8>> = stdin
        .lock()
        .lines()
        .map(|line| line.expect("Failed to read line").trim().as_bytes().to_vec())
        .filter(|row| !row.is_empty())
        .collect();

    let rows = grid.len();
    if rows == 0 {
        println!("0");
        return;
    }
    let cols = grid[0].len();

    let mut count: usize = 0;

    // 2. Pick each tree as the top-left corner (r, c)
    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] != b'#' {
                continue;
            }

            // Maximum side length `d` that stays within grid bounds
            let max_d = (rows - 1 - r).min(cols - 1 - c);

            // 3. Check the other 3 corners for every valid side length `d`
            for d in 1..= max_d {
                if grid[r][c + d] == b'#'
                    && grid[r + d][c] == b'#'
                    && grid[r + d][c + d] == b'#'
                {
                    count += 1;
                }
            }
        }
    }

    println!("{}", count);
}