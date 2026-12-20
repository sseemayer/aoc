use std::{
    collections::{BTreeSet, HashMap, HashSet, VecDeque},
    fmt::Display,
    ops::{Deref, DerefMut},
    str::FromStr,
};

use anyhow::{Context, Error, Result, bail};
use aoc::{direction::Direction, map::ParseMapTile, symmetric::Symmetric};
use colored::Colorize;
use lazy_static::lazy_static;
use regex::Regex;
use strum::IntoEnumIterator;

lazy_static! {
    static ref RE_ROOM_LINE: Regex = Regex::new("^Room \"([^\"])\":\\s*$").unwrap();
}

#[derive(Debug, Clone)]
struct RecursiveMap {
    map: aoc::map::Map<[i32; 2], char>,
}

impl Deref for RecursiveMap {
    type Target = aoc::map::Map<[i32; 2], char>;

    fn deref(&self) -> &Self::Target {
        &self.map
    }
}

impl DerefMut for RecursiveMap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.map
    }
}

impl FromStr for RecursiveMap {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let map = aoc::map::Map::from_str(s).context("Failed to parse recursive map")?;
        Ok(RecursiveMap { map })
    }
}

#[derive(Debug, Clone)]
struct MundaneMap {
    map: aoc::map::Map<[i32; 2], MundaneTile>,
    distances: HashMap<Symmetric<Direction>, usize>,
}

impl MundaneMap {
    fn from_map(map: aoc::map::Map<[i32; 2], MundaneTile>) -> Result<Self> {
        let mut shortest_distances: HashMap<Symmetric<[i32; 2]>, usize> = HashMap::new();

        // identify all empty border tiles
        let mut nodes = HashSet::new();
        let ([imin, jmin], [imax, jmax]) = map.get_extent();
        for i in imin..=imax {
            if let Some(MundaneTile::Empty) = map.get(&[i, jmin]) {
                nodes.insert([i, jmin]);
            }

            if let Some(MundaneTile::Empty) = map.get(&[i, jmax]) {
                nodes.insert([i, jmax]);
            }
        }

        for j in jmin..=jmax {
            if let Some(MundaneTile::Empty) = map.get(&[imin, j]) {
                nodes.insert([imin, j]);
            }

            if let Some(MundaneTile::Empty) = map.get(&[imax, j]) {
                nodes.insert([imax, j]);
            }
        }

        // from all nodes, perform BFS to find shortest distances to all tiles
        for a in &nodes {
            let mut queue: VecDeque<([i32; 2], usize)> = VecDeque::new();
            let mut seen: HashSet<[i32; 2]> = HashSet::from([*a]);
            queue.push_back((*a, 0));

            while let Some((b, dist)) = queue.pop_front() {
                let [ib, jb] = b;

                let min_dist = shortest_distances
                    .entry(Symmetric::new(*a, b))
                    .or_insert(dist);
                *min_dist = (*min_dist).min(dist);

                for direction in Direction::iter() {
                    let [di, dj] = direction.dpos();
                    let c = [ib + di, jb + dj];

                    if let Some(MundaneTile::Empty) = map.get(&c) {
                        if seen.contains(&c) {
                            continue;
                        }
                        seen.insert(c);
                        queue.push_back((c, dist + 1));
                    }
                }
            }
        }

        // we know that there is exactly one empty tile on each border,
        // so we can map directions to nodes
        let mut direction_to_border_node: HashMap<Direction, [i32; 2]> = HashMap::new();
        for [i, j] in nodes {
            if j == jmin {
                direction_to_border_node.insert(Direction::West, [i, j]);
            } else if j == jmax {
                direction_to_border_node.insert(Direction::East, [i, j]);
            } else if i == imin {
                direction_to_border_node.insert(Direction::North, [i, j]);
            } else if i == imax {
                direction_to_border_node.insert(Direction::South, [i, j]);
            }
        }

        // translate per-tile distances into per-direction distances
        let mut distances: HashMap<Symmetric<Direction>, usize> = HashMap::new();
        for (dir_a, a) in &direction_to_border_node {
            for (dir_b, b) in &direction_to_border_node {
                if dir_a == dir_b {
                    continue;
                }

                let dist = shortest_distances.get(&Symmetric::new(*a, *b));

                if let Some(dist) = dist {
                    distances.insert(Symmetric::new(*dir_a, *dir_b), *dist);
                }
            }
        }

        Ok(MundaneMap { map, distances })
    }
}

impl Deref for MundaneMap {
    type Target = aoc::map::Map<[i32; 2], MundaneTile>;

    fn deref(&self) -> &Self::Target {
        &self.map
    }
}

impl DerefMut for MundaneMap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.map
    }
}

impl FromStr for MundaneMap {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let map = aoc::map::Map::from_str(s).context("Failed to parse mundane map")?;
        MundaneMap::from_map(map)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MundaneTile {
    Empty,
    Wall,
}

impl Display for MundaneTile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MundaneTile::Empty => write!(f, "░"),
            MundaneTile::Wall => write!(f, "█"),
        }
    }
}

impl ParseMapTile for MundaneTile {
    fn from_char(c: char) -> Option<Self> {
        match c {
            ' ' => None,
            '#' => Some(MundaneTile::Wall),
            '.' => Some(MundaneTile::Empty),
            _ => None,
        }
    }
}

struct Database {
    recursive_maps: HashMap<char, RecursiveMap>,
    mundane_maps: HashMap<char, MundaneMap>,
}

impl Database {
    fn from_maps(
        recursive_maps: HashMap<char, RecursiveMap>,
        mundane_maps: HashMap<char, MundaneMap>,
    ) -> Result<Self> {
        let reference = mundane_maps.get(&'T').context("Missing room T")?;
        let ([imin, jmin], [imax, jmax]) = reference.get_extent();
        let size = imax - imin + 1;
        if imin != 0 || jmin != 0 || size < 3 || size % 2 == 0 || jmax + 1 != size {
            bail!("Room maps must be odd-sized squares of size at least 3");
        }
        for (&name, map) in &mundane_maps {
            if map.get_extent() != ([0, 0], [size - 1, size - 1]) {
                bail!("Room '{name}' has an inconsistent mundane map size");
            }
            for i in 0..size {
                for j in 0..size {
                    let tile = map.get(&[i, j]).context("Missing mundane map tile")?;
                    if i == 0 || j == 0 || i == size - 1 || j == size - 1 {
                        let door = ((i == 0 || i == size - 1) && j == size / 2)
                            || ((j == 0 || j == size - 1) && i == size / 2);
                        if (*tile == MundaneTile::Empty) != door {
                            bail!("Room '{name}' must have one centered door on each side");
                        }
                    }
                }
            }
        }
        for (&name, map) in &recursive_maps {
            if map.get_extent() != ([0, 0], [size - 1, size - 1]) {
                bail!("Room '{name}' has an inconsistent recursive map size");
            }
            for i in 0..size {
                for j in 0..size {
                    let tile = map.get(&[i, j]).context("Missing recursive map tile")?;
                    if !mundane_maps.contains_key(tile) || !recursive_maps.contains_key(tile) {
                        bail!("Room '{name}' refers to unknown room '{tile}'");
                    }
                }
            }
        }
        if recursive_maps.len() != mundane_maps.len() {
            bail!("Each room must have both maps");
        }
        Ok(Database {
            recursive_maps,
            mundane_maps,
        })
    }

    fn get_steps(
        &self,
        map: char,
        from: ([i32; 2], Direction),
        to: ([i32; 2], Direction),
        distances: &HashMap<char, HashMap<Symmetric<Direction>, usize>>,
    ) -> Option<usize> {
        let map = self.recursive_maps.get(&map)?;
        let mut queue: BTreeSet<(usize, ([i32; 2], Direction))> = BTreeSet::new();
        let mut seen: HashSet<([i32; 2], Direction)> = HashSet::new();
        queue.insert((0, from));

        while let Some((steps, (from_pos, from_dir))) = queue.pop_first() {
            if !seen.insert((from_pos, from_dir)) {
                continue;
            }
            let [i, j] = from_pos;
            if (from_pos, from_dir) == to {
                return Some(steps);
            }

            let tile = *map.get(&from_pos)?;
            for next_dir in Direction::iter() {
                if from_dir == next_dir {
                    continue;
                }
                if let Some(dist) = distances
                    .get(&tile)?
                    .get(&Symmetric::new(from_dir, next_dir))
                {
                    queue.insert((steps + dist, (from_pos, next_dir)));
                }
            }

            let [di, dj] = from_dir.dpos();
            let next_pos = [i + di, j + dj];
            if map.get(&next_pos).is_some() {
                queue.insert((steps + 1, (next_pos, from_dir.reverse())));
            }
        }

        None
    }

    // A block has many boundary openings, but the input is structured so that
    // every non-central one is disconnected from all other boundary openings.
    // Check this at each level rather than silently assuming it for any input.
    fn check_boundary(
        &self,
        name: char,
        distances: &HashMap<char, HashMap<Symmetric<Direction>, usize>>,
    ) -> Result<()> {
        let map = &self.recursive_maps[&name];
        let (_, [max, _]) = map.get_extent();
        let middle = max / 2;
        let mut seen = HashSet::new();
        for i in 0..=max {
            for j in 0..=max {
                for dir in Direction::iter() {
                    let start = ([i, j], dir);
                    if seen.contains(&start) {
                        continue;
                    }
                    let mut queue = VecDeque::from([start]);
                    seen.insert(start);
                    let mut boundary_count = 0;
                    let mut off_center = false;
                    while let Some(([r, c], side)) = queue.pop_front() {
                        let [dr, dc] = side.dpos();
                        let neighbor = [r + dr, c + dc];
                        if map.get(&neighbor).is_none() {
                            boundary_count += 1;
                            off_center |= match side {
                                Direction::North | Direction::South => c != middle,
                                Direction::East | Direction::West => r != middle,
                            };
                        } else {
                            let next = (neighbor, side.reverse());
                            if seen.insert(next) {
                                queue.push_back(next);
                            }
                        }
                        let tile = map.get(&[r, c]).unwrap();
                        for next_side in Direction::iter() {
                            let next = ([r, c], next_side);
                            if next_side != side
                                && distances[tile].contains_key(&Symmetric::new(side, next_side))
                                && seen.insert(next)
                            {
                                queue.push_back(next);
                            }
                        }
                    }
                    if boundary_count > 1 && off_center {
                        bail!("Room '{name}' has a connected off-center boundary opening");
                    }
                }
            }
        }
        Ok(())
    }

    fn solve(&self, recursion_level: usize) -> Result<usize> {
        let mut distances: HashMap<_, _> = self
            .mundane_maps
            .iter()
            .map(|(&name, map)| (name, map.distances.clone()))
            .collect();
        for _ in 0..=recursion_level {
            let mut next = HashMap::new();
            for &name in self.recursive_maps.keys() {
                self.check_boundary(name, &distances)?;
                let (_, [max, _]) = self.recursive_maps[&name].get_extent();
                let middle = max / 2;
                let door = |dir| match dir {
                    Direction::North => ([0, middle], dir),
                    Direction::East => ([middle, max], dir),
                    Direction::South => ([max, middle], dir),
                    Direction::West => ([middle, 0], dir),
                };
                let mut room_distances = HashMap::new();
                for from in Direction::iter() {
                    for to in Direction::iter().filter(|&to| to > from) {
                        if let Some(steps) = self.get_steps(name, door(from), door(to), &distances)
                        {
                            room_distances.insert(Symmetric::new(from, to), steps);
                        }
                    }
                }
                next.insert(name, room_distances);
            }
            distances = next;
        }
        distances
            .get(&'T')
            .and_then(|d| d.get(&Symmetric::new(Direction::West, Direction::East)))
            .copied()
            .context("No path across the workshop")
    }
}

impl FromStr for Database {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        enum ParserState {
            ExpectRoomLine,
            ExpectRecursiveMap {
                name: char,
                lines: Vec<String>,
            },
            ExpectMundaneMap {
                name: char,
                recursive_map: RecursiveMap,
                lines: Vec<String>,
            },
        }

        let mut state = ParserState::ExpectRoomLine;
        let mut mundane_maps = HashMap::new();
        let mut recursive_maps = HashMap::new();

        for line in s.lines() {
            match (&mut state, RE_ROOM_LINE.captures(line)) {
                (ParserState::ExpectRoomLine, None) => {
                    // skip to first room line
                }

                (ParserState::ExpectRoomLine, Some(caps)) => {
                    let name = caps
                        .get(1)
                        .unwrap()
                        .as_str()
                        .to_string()
                        .chars()
                        .next()
                        .unwrap();

                    state = ParserState::ExpectRecursiveMap {
                        name,
                        lines: Vec::new(),
                    };
                }

                (ParserState::ExpectRecursiveMap { name, lines }, None) => {
                    if line.trim().is_empty() && lines.is_empty() {
                        // skip empty lines
                    } else if line.trim().is_empty() && !lines.is_empty() {
                        let lines = lines.join("\n");
                        let recursive_map: RecursiveMap = lines.parse()?;

                        state = ParserState::ExpectMundaneMap {
                            name: *name,
                            recursive_map,
                            lines: Vec::new(),
                        };
                    } else {
                        lines.push(line.to_string());
                    }
                }

                (ParserState::ExpectRecursiveMap { name, lines: _ }, Some(_)) => {
                    bail!(
                        "Unexpected room line while parsing recursive map for room '{}'",
                        name
                    );
                }

                (
                    ParserState::ExpectMundaneMap {
                        name,
                        recursive_map,
                        lines,
                    },
                    None,
                ) => {
                    if line.trim().is_empty() && lines.is_empty() {
                        // skip empty lines
                    } else if line.trim().is_empty() && !lines.is_empty() {
                        let lines = lines.join("\n");
                        let mundane_map: MundaneMap = lines.parse()?;

                        mundane_maps.insert(*name, mundane_map);
                        recursive_maps.insert(*name, recursive_map.clone());

                        state = ParserState::ExpectRoomLine;
                    } else {
                        lines.push(line.to_string());
                    }
                }

                (
                    ParserState::ExpectMundaneMap {
                        name,
                        recursive_map: _,
                        lines: _,
                    },
                    Some(_caps),
                ) => {
                    bail!(
                        "Unexpected room line while parsing mundane map for room '{}'",
                        name
                    );
                }
            }
        }

        match state {
            ParserState::ExpectMundaneMap {
                name,
                recursive_map,
                lines,
            } if !lines.is_empty() => {
                let lines = lines.join("\n");
                let mundane_map = lines.parse()?;
                mundane_maps.insert(name, mundane_map);
                recursive_maps.insert(name, recursive_map);
            }
            ParserState::ExpectRoomLine => {}
            _ => bail!("Incomplete room at end of input"),
        }

        Database::from_maps(recursive_maps, mundane_maps)
    }
}

fn main() -> Result<()> {
    let input = match std::env::args().nth(1) {
        Some(path) => aoc::io::read_all(path.as_str())?,
        None => aoc::io::read_all((2026, 12))?,
    };
    let db: Database = input.parse()?;

    let part1 = db.solve(8)?;

    println!("{}: {}", "Part 1".green(), part1);

    Ok(())
}
