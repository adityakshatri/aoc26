use std::io::{self, Read};

fn min_instructions(line: &str) -> usize {
    let s = line.as_bytes();
    let n = s.len();

    for p in 1..=n {
        let mut template = vec![b'?'; p];
        let mut is_valid = true;

        for i in 0..n {
            if s[i] == b'?' {
                continue;
            }

            let slot = i % p;

            if template[slot] == b'?' {
                template[slot] = s[i];
            } else if template[slot] != s[i] {
                is_valid = false;
                break;
            }
        }

        if is_valid {
            return p;
        }
    }

    n
}

fn main() {
    let mut content = String::new();
    io::stdin()
        .read_to_string(&mut content)
        .expect("Failed to read input");

    let total: usize = content
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(min_instructions)
        .sum();

    println!("{}", total);
}