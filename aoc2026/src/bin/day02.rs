use anyhow::Result;
use colored::Colorize;

const COLORS: &'static str = "roygbv";
const N_COLORS: usize = COLORS.len();

/// Translate color input string into color indexes
fn parse_input(input: &str) -> Vec<usize> {
    input
        .chars()
        .filter_map(|c| {
            COLORS
                .chars()
                .enumerate()
                .find_map(|(i, r)| if r == c { Some(i) } else { None })
        })
        .collect()
}

/// Calculate number of steps to go from current color to next color
fn get_step(cur: usize, nxt: usize) -> usize {
    // 012345012345
    // roygbvroygbv
    //   X--^
    //   X----^
    if cur == nxt {
        N_COLORS
    } else {
        (nxt + N_COLORS - cur) % N_COLORS
    }
}

/// Process a sequence of colors and calculate the total number of steps needed to traverse them
fn process_sequence(input: &[usize]) -> usize {
    let mut steps = 0;
    let mut cur = 0;

    for &nxt in input {
        steps += get_step(cur, nxt);
        cur = nxt;
    }

    steps
}

/// Process the rearrangement of colors to maximize the number of steps needed to traverse them
fn process_longest(input: &[usize]) -> usize {
    let mut counts = vec![0usize; N_COLORS];
    for &color in input {
        counts[color] += 1;
    }

    let mut sum = 0;

    // start with r
    sum += counts[0] * N_COLORS;

    // go through the colors in reverse order, skipping the first color (r) - this maximizes steps
    let mut cur = 0;
    for (nxt, &n) in counts.iter().enumerate().skip(1).rev() {
        // only add steps if the color is present
        if n > 0 {
            // add steps to go from current color to next color
            sum += get_step(cur, nxt);

            // add steps to repeat the next color n - 1 times
            sum += (n - 1) * N_COLORS;

            cur = nxt;
        }
    }

    sum
}

fn main() -> Result<()> {
    //let input = parse_input("obbvb");
    //let input = parse_input("roygbvroygbvroygbv");
    let input = parse_input(&aoc::io::read_all((2026, 2))?);

    println!("{}: {}", "Part 1".green(), process_sequence(&input));
    println!("{}: {}", "Part 2".green(), process_longest(&input));

    Ok(())
}
