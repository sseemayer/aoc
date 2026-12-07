use std::{collections::HashMap, fmt::Display, str::FromStr};

use anyhow::{Context, Error, Result, anyhow, bail};
use colored::Colorize;
use lazy_static::lazy_static;
use regex::Regex;

use num_complex::Complex64;

lazy_static! {
    static ref RE_AT: Regex = Regex::new(r"^([^ ]+) is at ([-+]?\d+),([-+]?\d+)$").unwrap();
    static ref RE_DELTA: Regex =
        Regex::new(r"^([^ ]+) is ([-+]?\d+),([-+]?\d+) from ([^ ]+)$").unwrap();
    static ref RE_BETWEEN: Regex = Regex::new(r"^([^ ]+) is between ([^ ]+) and ([^ ]+)$").unwrap();
}

type NodeId = String;

#[derive(Debug, Clone)]
enum Instruction {
    At(isize, isize),
    Delta(isize, isize, NodeId),
    Between(NodeId, NodeId),
}

impl Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Instruction::At(x, y) => write!(f, "({},{})", x, y),
            Instruction::Delta(dx, dy, ref_id) => write!(f, "{}+({},{})", ref_id, dx, dy),
            Instruction::Between(ref1, ref2) => write!(f, "{}+{}/2", ref1, ref2),
        }
    }
}

const CONSTANT_SYMBOL: &'static str = "";

impl Instruction {
    fn to_equation(&self, key: NodeId) -> HashMap<NodeId, Complex64> {
        let mut out = HashMap::new();

        match self {
            // 0 = A + (x+yi)
            Instruction::At(x, y) => {
                out.insert(key.clone(), Complex64::new(1.0, 0.0));
                out.insert(
                    CONSTANT_SYMBOL.to_string(),
                    Complex64::new(*x as f64, *y as f64),
                );
            }

            // 0 = A + (dx+dyi) - B
            Instruction::Delta(dx, dy, ref_id) => {
                out.insert(key.clone(), Complex64::new(1.0, 0.0));
                out.insert(ref_id.clone(), Complex64::new(-1.0, 0.0));
                out.insert(
                    CONSTANT_SYMBOL.to_string(),
                    Complex64::new(*dx as f64, *dy as f64),
                );
            }

            // 0 = 2A - B - C
            Instruction::Between(ref1, ref2) => {
                out.insert(key.clone(), Complex64::new(2.0, 0.0));
                out.insert(ref1.clone(), Complex64::new(-1.0, 0.0));
                out.insert(ref2.clone(), Complex64::new(-1.0, 0.0));
            }
        }

        out
    }
}

#[derive(Debug)]
struct Knowledgebase {
    instructions: HashMap<NodeId, Vec<Instruction>>,
}

fn parse_instruction(s: &str) -> Result<(String, Instruction)> {
    if let Some(caps) = RE_AT.captures(s) {
        let id = caps[1].trim().to_string();
        let x: isize = caps[2].parse().context("Invalid x coordinate")?;
        let y: isize = caps[3].parse().context("Invalid y coordinate")?;
        return Ok((id, Instruction::At(x, y)));
    }
    if let Some(caps) = RE_DELTA.captures(s) {
        let id = caps[1].trim().to_string();
        let dx: isize = caps[2].parse().context("Invalid delta x")?;
        let dy: isize = caps[3].parse().context("Invalid delta y")?;
        let ref_id = caps[4].trim().to_string();
        return Ok((id, Instruction::Delta(dx, dy, ref_id)));
    }
    if let Some(caps) = RE_BETWEEN.captures(s) {
        let id = caps[1].trim().to_string();
        let ref1 = caps[2].trim().to_string();
        let ref2 = caps[3].trim().to_string();
        return Ok((id, Instruction::Between(ref1, ref2)));
    }

    bail!("Invalid instruction format: {}", s);
}

impl FromStr for Knowledgebase {
    type Err = Error;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        let mut instructions: HashMap<String, Vec<Instruction>> = HashMap::new();
        let mut symbols: HashMap<String, usize> = HashMap::new();
        symbols.insert("".to_string(), 0); // Add a dummy symbol for constant terms

        for line in s.lines() {
            let (id, instruction) =
                parse_instruction(line).context("Failed to parse instruction")?;

            instructions
                .entry(id.clone())
                .or_default()
                .push(instruction);
        }

        Ok(Self { instructions })
    }
}

impl Knowledgebase {
    fn solve(&self) -> HashMap<NodeId, Complex64> {
        let mut equations = Vec::new();
        for (id, instructions) in &self.instructions {
            for instruction in instructions {
                let equation = instruction.to_equation(id.clone());
                equations.push(equation);
            }
        }

        const EPS: f64 = 1e-9;

        let mut symbols: Vec<_> = equations
            .iter()
            .flat_map(|row| row.keys())
            .filter(|symbol| !symbol.is_empty())
            .cloned()
            .collect();
        symbols.sort();
        symbols.dedup();

        let mut pivots = Vec::new();
        let mut next_row = 0;

        for symbol in symbols {
            let pivot = (next_row..equations.len()).max_by(|&a, &b| {
                let magnitude = |i: usize| equations[i].get(&symbol).map_or(0.0, |v| v.norm());
                magnitude(a).total_cmp(&magnitude(b))
            });

            let Some(pivot) = pivot else { break };
            let coefficient = equations[pivot].get(&symbol).copied().unwrap_or_default();
            if coefficient.norm() <= EPS {
                continue;
            }

            equations.swap(next_row, pivot);
            for value in equations[next_row].values_mut() {
                *value /= coefficient;
            }

            let pivot_row = equations[next_row].clone();
            for (i, row) in equations.iter_mut().enumerate() {
                if i == next_row {
                    continue;
                }

                let factor = row.get(&symbol).copied().unwrap_or_default();
                if factor.norm() <= EPS {
                    continue;
                }

                for (key, value) in &pivot_row {
                    *row.entry(key.clone()).or_default() -= value * factor;
                }
            }

            pivots.push((symbol, next_row));
            next_row += 1;
        }

        pivots
            .into_iter()
            .map(|(symbol, row)| {
                let value = equations[row]
                    .get(CONSTANT_SYMBOL)
                    .copied()
                    .unwrap_or_default();
                (symbol, value)
            })
            .collect()
    }
}

fn main() -> Result<()> {
    //let kb: Knowledgebase = aoc::io::read_all("data/day07/example")?.parse()?;
    let kb: Knowledgebase = aoc::io::read_all((2026, 7))?.parse()?;

    let solution = kb.solve();

    let part1 = solution["SHOVEL"];
    println!("{}: {},{}", "Part 1".green(), part1.re, part1.im);

    let part2 = solution["X"];
    println!("{}: {},{}", "Part 2".green(), part2.re, part2.im);

    Ok(())
}
