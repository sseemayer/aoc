use std::{
    collections::BTreeMap,
    ops::{Add, Deref, Neg, RangeInclusive},
    str::FromStr,
};

use anyhow::{Context, Error, Result, bail};
use colored::Colorize;
use lazy_static::lazy_static;
use regex::Regex;

lazy_static! {
    static ref RE_ADD: Regex = Regex::new(r"^acc = acc \+ ([+-]?\d+)$").unwrap();
    static ref RE_SUB: Regex = Regex::new(r"^acc = ([+-]?\d+) - acc$").unwrap();
    static ref RE_COND: Regex = Regex::new(r"^acc ([<>]) ([+-]?\d+)$").unwrap();
}

#[derive(Debug, Clone)]
enum Operation {
    // acc = acc + n
    Add(isize),

    // acc = n - acc
    Subtract(isize),
}

impl FromStr for Operation {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(caps) = RE_ADD.captures(s) {
            let n = caps[1].parse::<isize>().context(format!(
                "Failed to parse number in add operation: {}",
                &caps[1]
            ))?;
            Ok(Operation::Add(n))
        } else if let Some(caps) = RE_SUB.captures(s) {
            let n = caps[1]
                .parse::<isize>()
                .context("Failed to parse number in subtract operation")?;
            Ok(Operation::Subtract(n))
        } else {
            bail!("Invalid operation format: '{}'", s);
        }
    }
}

#[derive(Debug, Clone)]
enum Condition {
    Always,
    GreaterThan(isize),
    LessThan(isize),
}

impl FromStr for Condition {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.trim().is_empty() {
            Ok(Condition::Always)
        } else if let Some(caps) = RE_COND.captures(s) {
            let n = caps[2]
                .parse::<isize>()
                .context("Failed to parse number in condition")?;
            match &caps[1] {
                ">" => Ok(Condition::GreaterThan(n)),
                "<" => Ok(Condition::LessThan(n)),
                _ => bail!("Invalid condition operator: '{}'", &caps[1]),
            }
        } else {
            bail!("Invalid condition format: '{}'", s);
        }
    }
}

#[derive(Debug, Clone)]
struct Instruction {
    operation: Operation,
    condition: Condition,
}

impl FromStr for Instruction {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (operation, condition) = s.split_once(" if ").unwrap_or((s, ""));

        let operation = operation.parse()?;
        let condition = condition.parse()?;
        Ok(Instruction {
            operation,
            condition,
        })
    }
}

impl Instruction {
    // Compute what intervals of numbers can be reached by applying this instruction to the given
    // interval of numbers.
    //
    // interval is a range of values for acc, and the result is a vector of intervals that can be
    // reached by applying the instruction to any value in the input interval.
    fn apply(&self, interval: Interval) -> Vec<Interval> {
        match (&self.operation, &self.condition) {
            (Operation::Add(a), Condition::Always) => vec![interval + *a],
            (Operation::Add(a), Condition::GreaterThan(b)) => {
                let [x, y] = interval.split(*b as i128 + 1);
                x.into_iter().chain(y.map(|y| y + *a)).collect()
            }
            (Operation::Add(a), Condition::LessThan(b)) => {
                let [x, y] = interval.split(*b as i128);
                x.map(|x| x + *a).into_iter().chain(y).collect()
            }
            (Operation::Subtract(a), Condition::Always) => {
                vec![(-interval) + *a]
            }
            (Operation::Subtract(a), Condition::GreaterThan(b)) => {
                let [x, y] = interval.split(*b as i128 + 1);
                x.into_iter().chain(y.map(|y| (-y) + *a)).collect()
            }
            (Operation::Subtract(a), Condition::LessThan(b)) => {
                let [x, y] = interval.split(*b as i128);
                x.map(|x| (-x) + *a).into_iter().chain(y).collect()
            }
        }
    }
}

#[derive(Debug, Clone)]
struct Interval(RangeInclusive<isize>, usize);

impl Deref for Interval {
    type Target = RangeInclusive<isize>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Interval {
    fn single(value: isize) -> Self {
        Interval(value..=value, 1)
    }

    fn maximum() -> Self {
        Interval(isize::MIN..=isize::MAX, 1)
    }

    fn split(&self, point: i128) -> [Option<Interval>; 2] {
        let start = *self.start() as i128;
        let end = *self.end() as i128;
        let left_end = (point - 1).min(end);
        let right_start = point.max(start);

        [
            (start <= left_end).then(|| Interval(start as isize..=left_end as isize, self.1)),
            (right_start <= end).then(|| Interval(right_start as isize..=end as isize, self.1)),
        ]
    }
}

impl Add<isize> for Interval {
    type Output = Interval;

    fn add(self, rhs: isize) -> Self::Output {
        let start = self.start().saturating_add(rhs);
        let end = self.end().saturating_add(rhs);
        Interval(start..=end, self.1)
    }
}

impl Neg for Interval {
    type Output = Interval;

    fn neg(self) -> Self::Output {
        let start = self.start().saturating_neg();
        let end = self.end().saturating_neg();
        Interval(end..=start, self.1)
    }
}

fn simplify(intervals: &[Interval]) -> Vec<Interval> {
    let mut counts: BTreeMap<i128, isize> = BTreeMap::new();

    for interval in intervals {
        *counts.entry(*interval.start() as i128).or_default() += interval.1 as isize;
        *counts.entry(*interval.end() as i128 + 1).or_default() -= interval.1 as isize;
    }

    let mut out = Vec::new();
    let mut count = 0isize;
    let mut start = None;

    for (p, n) in counts {
        if let Some(start) = start {
            if count != 0 {
                out.push(Interval(start as isize..=(p - 1) as isize, count as usize));
            }
        }
        start = Some(p);
        count += n;
    }

    assert!(count == 0, "Unbalanced interval counts");

    out
}

fn run(input: &[Instruction], interval: Interval) -> Vec<Interval> {
    let mut intervals = vec![interval];

    for instruction in input {
        let mut new_intervals = Vec::new();
        for interval in &intervals {
            new_intervals.extend(instruction.apply(interval.clone()));
        }
        intervals = simplify(&new_intervals);
    }

    intervals
}

fn main() -> Result<()> {
    //let input: Vec<Instruction> = aoc::io::read_lines("data/day11/example")?;
    let input: Vec<Instruction> = aoc::io::read_lines((2026, 11))?;

    let part1 = run(&input, Interval::single(2026));
    let part1 = part1.first().unwrap();
    println!("{}: {}", "Part 1".green(), part1.start());

    let part2 = run(&input, Interval::maximum())
        .into_iter()
        .filter_map(|interval| {
            if interval.contains(&2026) {
                Some(interval.1)
            } else {
                None
            }
        })
        .sum::<usize>();

    println!("{}: {}", "Part 2".green(), part2);
    Ok(())
}
