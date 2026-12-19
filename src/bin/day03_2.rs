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
let cols = grid[0].len();
let mut count = 0;

for r in 0..rows {
    for c in 0..cols {
        // Max bounding box offset from (r, c) so r + d < rows and c + d < cols
        let max_d = (rows - 1 - r).min(cols - 1 - c);

        for d in 1..=max_d {
            // e = 0 handles the axis-aligned square; 1..d handles all rotations.
            // Stopping at d - 1 avoids double-counting the axis-aligned square at e = d.
            for e in 0..d {
                if grid[r][c + e] == b'#'
                    && grid[r + e][c + d] == b'#'
                    && grid[r + d][c + d - e] == b'#'
                    && grid[r + d - e][c] == b'#'
                {
                    count += 1;
                }
            }
        }
    }
}
    println!("{}", count);
}
