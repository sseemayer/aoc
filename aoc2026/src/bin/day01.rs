use anyhow::Result;
use colored::Colorize;

use std::collections::HashMap;

fn main() -> Result<()> {
    let ids: Vec<isize> = aoc::io::read_lines((2026, 1))?;

    let mut counts: HashMap<isize, usize> = HashMap::new();
    for id in ids {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut counts: Vec<(usize, isize)> =
        counts.into_iter().map(|(id, count)| (count, id)).collect();
    counts.sort_by_key(|(count, id)| (usize::MAX - *count, *id));

    let prod = counts
        .iter()
        .take(3)
        .map(|(_count, id)| *id)
        .product::<isize>();

    let prod2 = counts
        .iter()
        .rev()
        .take(3)
        .map(|(_count, id)| *id)
        .product::<isize>();

    println!("{}: {}", "Part 1".green(), prod);

    println!("{}: {}", "Part 2".green(), prod2);

    Ok(())
}
