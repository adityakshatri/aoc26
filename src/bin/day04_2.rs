use std::io::{self, Read};

fn min_instructions(s: &[u8]) -> usize {
    let n = s.len();
    if n == 0 {
        return 0;
    }

    let known: Vec<(usize, u8)> = s
        .iter()
        .copied()
        .enumerate()
        .filter(|&(_, ch)| ch != b'?')
        .collect();

    let mut template = vec![b'?'; n];

    for p in 1..=n {
        template[..p].fill(b'?');
        let mut is_valid = true;

        for &(i, ch) in &known {
            let slot = i % p;
            if template[slot] == b'?' {
                template[slot] = ch;
            } else if template[slot] != ch {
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

    // Strip all newlines (\n, \r) and spaces into one continuous series
    let cleaned: Vec<u8> = content
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();

    println!("Size: {}", cleaned.len());
    println!("Minimum instructions: {}", min_instructions(&cleaned));
}