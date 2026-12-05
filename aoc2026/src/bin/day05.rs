use std::{collections::HashSet, str::FromStr};

use anyhow::{Context, Error, Result, bail};
use colored::Colorize;
use std::collections::VecDeque;

use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    static ref RE_OPERATION: Regex = Regex::new(r"\[([^\]]+)\]").unwrap();
    static ref RE_TYPE: Regex = Regex::new(r"^(\d+)$").unwrap();
    static ref RE_MULTIPLY: Regex = Regex::new(r"^\*(\d+)$").unwrap();
    static ref RE_DIVIDE: Regex = Regex::new(r"^/(\d+)$").unwrap();
    static ref RE_SUBSTITUTE: Regex = Regex::new(r"^(\d+)->(\d+)$").unwrap();
    static ref RE_OCTAL: Regex = Regex::new(r"^oct$").unwrap();
    static ref RE_BACKSPACE: Regex = Regex::new(r"^bksp$").unwrap();
}

#[derive(Debug, Clone)]
enum Operation {
    Type(usize),
    Multiply(usize),
    Divide(usize),
    Substitute(usize, usize),
    Octal,
    Backspace,
}

impl FromStr for Operation {
    type Err = Error;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        if let Some(m) = RE_TYPE.captures(s) {
            let n = m.get(1).unwrap().as_str().parse()?;
            return Ok(Operation::Type(n));
        }

        if let Some(m) = RE_MULTIPLY.captures(s) {
            let n = m.get(1).unwrap().as_str().parse()?;
            return Ok(Operation::Multiply(n));
        }

        if let Some(m) = RE_DIVIDE.captures(s) {
            let n = m.get(1).unwrap().as_str().parse()?;
            return Ok(Operation::Divide(n));
        }

        if let Some(m) = RE_SUBSTITUTE.captures(s) {
            let n1 = m.get(1).unwrap().as_str().parse()?;
            let n2 = m.get(2).unwrap().as_str().parse()?;
            return Ok(Operation::Substitute(n1, n2));
        }

        if let Some(_m) = RE_OCTAL.captures(s) {
            return Ok(Operation::Octal);
        }

        if let Some(_m) = RE_BACKSPACE.captures(s) {
            return Ok(Operation::Backspace);
        }

        bail!("Invalid operation: {}", s);
    }
}

impl Operation {
    fn apply_to(&self, current: usize) -> usize {
        match self {
            Operation::Type(n) => (current * 10) + n,
            Operation::Multiply(n) => current * n,
            Operation::Divide(n) => current / n,
            Operation::Substitute(n1, n2) => current
                .to_string()
                .replace(&n1.to_string(), &n2.to_string())
                .parse()
                .expect("Valid replacement"),
            Operation::Octal => usize::from_str_radix(&format!("{:o}", current), 10)
                .expect("Valid octal conversion"),
            Operation::Backspace => current / 10,
        }
    }
}

fn parse_ops(input: &str) -> Result<Vec<Operation>> {
    let mut ops = Vec::new();
    for cap in RE_OPERATION.captures_iter(input) {
        let op_str = cap.get(1).unwrap().as_str();
        let op = Operation::from_str(op_str)
            .with_context(|| format!("Failed to parse operation: {}", op_str))?;
        ops.push(op);
    }
    Ok(ops)
}

type State = (usize, usize); // (current value, steps taken)

fn reachable(ops: &[Operation], start: usize, max_steps: usize, max_value: usize) -> usize {
    let mut queue: VecDeque<State> = VecDeque::new();
    let mut seen: HashSet<usize> = HashSet::new();
    queue.push_back((start, 0));

    while let Some((current, steps)) = queue.pop_front() {
        if steps >= max_steps {
            continue;
        }

        for op in ops {
            let next = op.apply_to(current);

            if next > max_value {
                continue;
            }

            if seen.insert(next) {
                queue.push_back((next, steps + 1));
            }
        }
    }

    seen.into_iter().sum()
}

fn main() -> Result<()> {
    //let input = aoc::io::read_all("data/day05/example")?;
    let input = aoc::io::read_all((2026, 5))?;

    let ops = parse_ops(&input)?;

    //println!("{:?}", ops);

    let part1 = reachable(&ops, 0, 3, 9999);
    println!("{}: {}", "Part 1".green(), part1);

    let part2 = reachable(&ops, 0, 1000, 9999);
    println!("{}: {}", "Part 2".green(), part2);
    Ok(())
}
