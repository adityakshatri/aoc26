//use the same input as day05.rs
use std::collections::HashSet;
use std::io::{self, Read};

#[derive(Debug)]
enum Op {
    Append(String),
    Mul(u128),
    Div(u128),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Op {
    fn apply(&self, x: u128) -> u128 {
        match self {
            Op::Append(a) => {
                if x == 0 {
                    a.parse().unwrap_or(0)
                } else {
                    format!("{}{}", x, a).parse().unwrap()
                }
            }
            Op::Mul(a) => x * a,
            Op::Div(a) => x / a, // Integer division rounds down for unsigned values
            Op::Replace(a, b) => {
                let s = x.to_string().replace(a.as_str(), b.as_str());
                // parse() automatically strips leading zeros (e.g. "008" -> 8, "00" -> 0)
                s.parse().unwrap_or(0)
            }
            Op::Oct => format!("{:o}", x).parse().unwrap(),
            Op::Bksp => x / 10, // Single-digit values naturally become 0
        }
    }

    fn parse(token: &str) -> Option<Self> {
        let inner = token.trim().strip_prefix('[')?.strip_suffix(']')?;
        if inner == "oct" {
            Some(Op::Oct)
        } else if inner == "bksp" {
            Some(Op::Bksp)
        } else if let Some(rest) = inner.strip_prefix('*') {
            Some(Op::Mul(rest.parse().ok()?))
        } else if let Some(rest) = inner.strip_prefix('/') {
            Some(Op::Div(rest.parse().ok()?))
        } else if let Some((a, b)) = inner.split_once("->") {
            Some(Op::Replace(a.to_string(), b.to_string()))
        } else {
            Some(Op::Append(inner.to_string()))
        }
    }
}


fn sum_reachable(ops: &[Op], max_ops: usize) -> u128 {
    let mut visited = HashSet::from([0u128]);
    let mut frontier = vec![0u128];

    for _ in 0..max_ops {
        let mut next_frontier = Vec::new();

        for &x in &frontier {
            for op in ops {
                let next = op.apply(x);
                if next >9999{
                    continue;
                }
                else if visited.insert(next) {
                    next_frontier.push(next);
                }
            }
        }

        frontier = next_frontier;
    }

    visited.into_iter().sum()
}


fn main() {
    let mut content = String::new();
    io::stdin()
        .read_to_string(&mut content)
        .expect("Failed to read input");

    // Reads space- or newline-separated tokens like: [3] [*11] [/7] [1->8] [oct] [bksp]
    let ops: Vec<Op> = content
        .split_whitespace()
        .filter_map(Op::parse)
        .collect();

    println!("{}", sum_reachable(&ops, 64));
}