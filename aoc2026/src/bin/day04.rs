use std::str::FromStr;

use anyhow::{Context, Result, bail};
use colored::Colorize;

struct Pattern {
    pattern: Vec<Option<char>>,
}

impl FromStr for Pattern {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, !> {
        let pattern = s
            .chars()
            .map(|c| if c == '?' { None } else { Some(c) })
            .collect();
        Ok(Pattern { pattern })
    }
}

impl std::fmt::Display for Pattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for c in &self.pattern {
            match c {
                Some(c) => write!(f, "{}", c)?,
                None => write!(f, "{}", "?".yellow())?,
            }
        }
        Ok(())
    }
}

impl Pattern {
    fn solve(&self) -> Result<Pattern> {
        'outer: for w in 1..=self.pattern.len() {
            let mut solution = vec![None; w];

            for (i, c) in self.pattern.iter().enumerate() {
                let s = &mut solution[i % w];

                if let Some(s) = s {
                    if let Some(c) = c {
                        if *s != *c {
                            // we have already constrained the solution with another character,
                            // so we cannot solve with this window size
                            continue 'outer;
                        }
                    }
                } else if let Some(c) = c {
                    *s = Some(*c);
                }
            }

            return Ok(Pattern { pattern: solution });
        }

        bail!("No solution found");
    }

    fn merge(patterns: &[Pattern]) -> Pattern {
        let merged = patterns
            .iter()
            .flat_map(|p| p.pattern.iter().cloned())
            .collect::<Vec<_>>();

        Pattern { pattern: merged }
    }
}

fn main() -> Result<()> {
    //let patterns: Vec<Pattern> = aoc::io::read_lines("data/day04/example")?;
    let patterns: Vec<Pattern> = aoc::io::read_lines((2026, 4))?;

    let mut total = 0;
    for pattern in &patterns {
        let solution = pattern.solve().context("Failed to solve pattern")?;
        // println!("{}: {} ({})", pattern, solution, solution.pattern.len());

        total += solution.pattern.len();
    }

    println!("{}: {}", "Part 1".green(), total);

    let merged = Pattern::merge(&patterns);
    let solution = merged.solve().context("Failed to solve merged pattern")?;

    println!("{}: {}", "Part 2".green(), solution.pattern.len());

    Ok(())
}
