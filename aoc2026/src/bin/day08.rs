use anyhow::Result;
use colored::Colorize;

fn get_idx(seed_len: usize, mut idx: usize) -> usize {
    while idx >= seed_len {
        // step    characters added     total added
        // 0       0                    0
        // 1       1                    1
        // 2       2                    3
        // 3       3                    6
        // 4       4                    10
        // n       n                    n*(n+1)/2

        // find the smallest step such that n*(n+1)/2 >= idx - seed_len
        let mut offset = idx - seed_len;
        let step = (8 * offset + 1).isqrt().div_ceil(2);
        offset -= step * (step - 1) / 2;

        idx = (2 * step - 2) - offset;
    }

    idx
}

fn solve(seed: &str, start: usize, len: usize) -> String {
    let seed: Vec<char> = seed.chars().collect();

    let start = start - 1;

    let mut result = String::new();
    for idx in start..(start + len) {
        let c = seed[get_idx(seed.len(), idx)];

        result.push(c);
    }

    return result;
}

fn main() -> Result<()> {
    let seed = "hqrnpjkg";
    let steps = 1244;
    let len = 16;
    println!("{}: {}", "Part 1".green(), solve(seed, steps, len));
    println!(
        "{}: {}",
        "Part 2".green(),
        solve(seed, 100000000000000 + steps, len)
    );
    Ok(())
}
