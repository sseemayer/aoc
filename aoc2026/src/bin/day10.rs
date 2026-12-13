use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

use anyhow::{Context, Result, bail};
use aoc::{direction::Direction, map::ParseMapTile};
use colored::Colorize;
use strum::IntoEnumIterator;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Path,
    Wall,
    Robot,
    Shelter,
}

type Map = aoc::map::Map<[i32; 2], Tile>;

impl ParseMapTile for Tile {
    fn from_char(c: char) -> Option<Self> {
        match c {
            '.' => Some(Tile::Path),
            '#' => Some(Tile::Wall),
            '@' => Some(Tile::Robot),
            'S' => Some(Tile::Shelter),
            _ => None,
        }
    }
}

impl std::fmt::Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Tile::Path => write!(f, "{}", ".".dimmed()),
            Tile::Wall => write!(f, "{}", "#".dimmed()),
            Tile::Robot => write!(f, "{}", "@".bright_green()),
            Tile::Shelter => write!(f, "{}", "S".bright_yellow()),
        }
    }
}

impl Tile {
    fn is_walkable(&self) -> bool {
        matches!(self, Tile::Path | Tile::Robot | Tile::Shelter)
    }
}

fn part1(map: &Map) -> Result<usize> {
    let mut robot_positions = map.find_all(&Tile::Robot);
    robot_positions.sort();

    let robot_solutions: Vec<usize> = robot_positions
        .into_iter()
        .map(|pos| {
            let mut visited: HashSet<[i32; 2]> = HashSet::new();
            let mut queue: VecDeque<([i32; 2], usize)> = VecDeque::new();

            visited.insert(pos);
            queue.push_back((pos, 0));

            while let Some((current_pos, steps)) = queue.pop_front() {
                if let Some(Tile::Shelter) = map.get(&current_pos) {
                    return Ok(steps);
                }

                for direction in Direction::iter() {
                    let [di, dj] = direction.dpos();
                    let next_pos = [current_pos[0] + di, current_pos[1] + dj];

                    if !visited.contains(&next_pos) {
                        if let Some(tile) = map.get(&next_pos) {
                            if tile.is_walkable() {
                                visited.insert(next_pos);
                                queue.push_back((next_pos, steps + 1));
                            }
                        }
                    }
                }
            }

            bail!("No solution found for robot at position {:?}", pos);
        })
        .collect::<Result<_>>()?;

    Ok(robot_solutions.into_iter().sum())
}

fn find_shelter(map: &Map, start: [i32; 2]) -> Option<[i32; 2]> {
    let mut queue = VecDeque::from([start]);
    let mut seen = HashSet::from([start]);

    while let Some(pos) = queue.pop_front() {
        if matches!(map.get(&pos), Some(Tile::Shelter)) {
            return Some(pos);
        }

        for direction in Direction::iter() {
            let [di, dj] = direction.dpos();
            let next_pos = [pos[0] + di, pos[1] + dj];
            if map.get(&next_pos).is_some_and(Tile::is_walkable) && seen.insert(next_pos) {
                queue.push_back(next_pos);
            }
        }
    }

    None
}

struct RobotCell {
    moves: Vec<[usize; 4]>,
    predecessors: Vec<[Vec<usize>; 4]>,
    shelter: usize,
}

impl RobotCell {
    fn new(map: &Map, start: [i32; 2]) -> Result<Self> {
        let shelter = find_shelter(map, start).context("Not all robots can reach a shelter")?;
        let directions: Vec<_> = Direction::iter()
            .map(|direction| direction.dpos())
            .collect();
        let mut positions = vec![start];
        let mut indices = HashMap::from([(start, 0)]);
        let mut current = 0;
        while current < positions.len() {
            let pos = positions[current];
            for &[di, dj] in &directions {
                let next = [pos[0] + di, pos[1] + dj];
                if map.get(&next).is_some_and(Tile::is_walkable) && !indices.contains_key(&next) {
                    indices.insert(next, positions.len());
                    positions.push(next);
                }
            }
            current += 1;
        }

        let mut moves = vec![[0; 4]; positions.len()];
        let mut predecessors = vec![std::array::from_fn(|_| Vec::new()); positions.len()];
        for (index, pos) in positions.iter().enumerate() {
            for (direction, &[di, dj]) in directions.iter().enumerate() {
                let next = [pos[0] + di, pos[1] + dj];
                let next_index = indices.get(&next).copied().unwrap_or(index);
                moves[index][direction] = next_index;
                predecessors[next_index][direction].push(index);
            }
        }

        Ok(Self {
            moves,
            predecessors,
            shelter: indices[&shelter],
        })
    }

    fn distances(&self) -> Vec<u32> {
        let mut distances = vec![u32::MAX; self.moves.len()];
        let mut queue = VecDeque::from([self.shelter]);
        distances[self.shelter] = 0;
        while let Some(pos) = queue.pop_front() {
            for predecessors in &self.predecessors[pos] {
                for &previous in predecessors {
                    if distances[previous] == u32::MAX {
                        distances[previous] = distances[pos] + 1;
                        queue.push_back(previous);
                    }
                }
            }
        }
        distances
    }
}

struct PairDistances {
    first: usize,
    second: usize,
    second_size: usize,
    distances: Vec<u32>,
}

impl PairDistances {
    fn new(first: usize, second: usize, cells: &[RobotCell]) -> Result<Self> {
        let a = &cells[first];
        let b = &cells[second];
        let second_size = b.moves.len();
        let size = a
            .moves
            .len()
            .checked_mul(second_size)
            .context("Robot pair is too large")?;
        let mut distances = vec![u32::MAX; size];
        let goal = a.shelter * second_size + b.shelter;
        let mut queue = VecDeque::from([goal]);
        distances[goal] = 0;

        // Reverse each shared command. Blocked robots are their own predecessors.
        while let Some(state) = queue.pop_front() {
            let (pos_a, pos_b) = (state / second_size, state % second_size);
            for direction in 0..4 {
                for &prev_a in &a.predecessors[pos_a][direction] {
                    for &prev_b in &b.predecessors[pos_b][direction] {
                        let previous = prev_a * second_size + prev_b;
                        if distances[previous] == u32::MAX {
                            distances[previous] = distances[state] + 1;
                            queue.push_back(previous);
                        }
                    }
                }
            }
        }

        Ok(Self {
            first,
            second,
            second_size,
            distances,
        })
    }

    fn distance(&self, positions: &[usize]) -> u32 {
        self.distances[positions[self.first] * self.second_size + positions[self.second]]
    }
}

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum RobotState {
    Packed(u128),
    Wide(Box<[usize]>),
}

struct StateCodec {
    // Fall back to an unpacked state when the positions do not fit in 128 bits.
    fields: Option<Vec<(u32, u128)>>,
}

impl StateCodec {
    fn new(cells: &[RobotCell]) -> Self {
        let mut shift = 0;
        let mut fields = Vec::new();
        for cell in cells {
            let bits = (usize::BITS - (cell.moves.len() - 1).leading_zeros()).max(1);
            if shift + bits > 128 {
                return Self { fields: None };
            }
            fields.push((shift, u128::MAX >> (128 - bits)));
            shift += bits;
        }
        Self {
            fields: Some(fields),
        }
    }

    fn encode(&self, positions: &[usize]) -> RobotState {
        match &self.fields {
            Some(fields) => RobotState::Packed(
                positions
                    .iter()
                    .zip(fields)
                    .fold(0, |state, (&pos, &(shift, _))| {
                        state | (pos as u128) << shift
                    }),
            ),
            None => RobotState::Wide(positions.into()),
        }
    }

    fn decode(&self, state: &RobotState, positions: &mut [usize]) {
        match state {
            RobotState::Packed(state) => {
                for (pos, &(shift, mask)) in positions.iter_mut().zip(self.fields.as_ref().unwrap())
                {
                    *pos = ((state >> shift) & mask) as usize;
                }
            }
            RobotState::Wide(state) => positions.copy_from_slice(state),
        }
    }
}

fn pair_heuristic(positions: &[usize], pairs: &[PairDistances]) -> Option<usize> {
    // Any shared command sequence must solve every pair, so the maximum pair
    // distance is a lower bound; an unreachable pair makes the state impossible.
    let mut distance = 0;
    for pair in pairs {
        let pair_distance = pair.distance(positions);
        if pair_distance == u32::MAX {
            return None;
        }
        distance = distance.max(pair_distance as usize);
    }
    Some(distance)
}

fn part2(map: &Map) -> Result<usize> {
    let mut robot_positions = map.find_all(&Tile::Robot);
    robot_positions.sort();
    let cells: Vec<_> = robot_positions
        .iter()
        .map(|&pos| RobotCell::new(map, pos))
        .collect::<Result<_>>()?;
    if cells.is_empty() {
        return Ok(0);
    }
    if cells.len() == 1 {
        return Ok(cells[0].distances()[0] as usize);
    }

    let mut pairs = Vec::new();
    for first in 0..cells.len() {
        for second in first + 1..cells.len() {
            pairs.push(PairDistances::new(first, second, &cells)?);
        }
    }
    let mut positions = vec![0; cells.len()];
    let initial_distance = pair_heuristic(&positions, &pairs).context("No solution found")?;
    if cells.len() == 2 {
        return Ok(initial_distance);
    }

    let codec = StateCodec::new(&cells);
    let start = codec.encode(&positions);
    let goal = codec.encode(&cells.iter().map(|cell| cell.shelter).collect::<Vec<_>>());

    let mut queue = BinaryHeap::new();
    let mut best_steps = HashMap::new();
    queue.push(Reverse((initial_distance, Reverse(0), start.clone())));
    best_steps.insert(start, 0);
    let mut next_positions = positions.clone();

    while let Some(Reverse((_, Reverse(steps), state))) = queue.pop() {
        if steps > best_steps[&state] {
            continue;
        }
        if state == goal {
            return Ok(steps);
        }
        codec.decode(&state, &mut positions);
        for direction in 0..4 {
            for (index, cell) in cells.iter().enumerate() {
                next_positions[index] = cell.moves[positions[index]][direction];
            }
            let next_state = codec.encode(&next_positions);
            let next_steps = steps + 1;
            if best_steps
                .get(&next_state)
                .is_none_or(|&best| next_steps < best)
            {
                if let Some(heuristic) = pair_heuristic(&next_positions, &pairs) {
                    best_steps.insert(next_state.clone(), next_steps);
                    queue.push(Reverse((
                        next_steps + heuristic,
                        Reverse(next_steps),
                        next_state,
                    )));
                }
            }
        }
    }

    bail!("No solution found");
}

fn main() -> Result<()> {
    //let input = aoc::io::read_all("data/day10/example")?;
    let input = aoc::io::read_all((2026, 10))?;

    let maps: Vec<Map> = input
        .split("\n\n")
        .map(|s| s.parse().context("Failed to parse map"))
        .collect::<Result<_>>()?;

    let solutions: Vec<usize> = maps.iter().map(|map| part1(map)).collect::<Result<_>>()?;

    let part1 = solutions
        .iter()
        .cloned()
        .reduce(|a, b| a * b)
        .context("No solutions found")?;

    println!("{}: {}", "Part 1".green(), part1);

    let solutions: Vec<usize> = maps.iter().map(|map| part2(map)).collect::<Result<_>>()?;
    let part2 = solutions
        .iter()
        .cloned()
        .reduce(|a, b| a * b)
        .context("No solutions found")?;

    println!("{}: {}", "Part 2".green(), part2);
    Ok(())
}
