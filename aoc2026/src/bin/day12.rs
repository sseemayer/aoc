use std::{
    collections::{BTreeSet, HashMap, HashSet, VecDeque},
    fmt::Display,
    ops::{Deref, DerefMut},
    str::FromStr,
};

use anyhow::{Context, Error, Result, anyhow, bail};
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
            let mut seen: HashSet<[i32; 2]> = HashSet::new();
            queue.push_back((*a, 0));

            while let Some((b, dist)) = queue.pop_front() {
                let [ib, jb] = b;

                let min_dist = shortest_distances
                    .entry(Symmetric::new(*a, b))
                    .or_insert(dist);
                *min_dist = dist.min(dist);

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
        recursion_level: usize,
    ) -> Option<usize> {
        // steps, (pos, dir)
        let mut queue: BTreeSet<(usize, ([i32; 2], Direction))> = BTreeSet::new();
        let mut seen: HashSet<([i32; 2], Direction)> = HashSet::new();
        queue.insert((0, from));

        while let Some((steps, (from_pos, from_dir))) = queue.pop_first() {
            dbg!(map, from_pos, from_dir);
            if (from_pos, from_dir) == to {
                return Some(steps);
            }

            // get the steps it would take to go from one border of the current tile to another
            let tile = *self.recursive_maps.get(&map)?.get(&from_pos)?;
            for next_dir in Direction::iter() {
                if from_dir == next_dir {
                    continue;
                }

                let next = (from_pos, next_dir);
                if seen.contains(&next) {
                    continue;
                }

                seen.insert(next);

                if recursion_level == 0 {
                    if let Some(map) = self.mundane_maps.get(&tile) {
                        if let Some(dist) = map.distances.get(&Symmetric::new(from_dir, next_dir)) {
                            queue.insert((steps + dist, next));
                        }
                    }
                } else {
                    todo!()
                };
            }

            // get the steps it would take to walk from the current tile to the next tile in the
            // recursive map
            if let Some(map) = self.recursive_maps.get(&map) {
                let [di, dj] = from_dir.dpos();
                let next_pos = [from_pos[0] + di, from_pos[1] + dj];
                let next_dir = from_dir.reverse();

                if let Some(_) = map.get(&next_pos) {
                    let next = (next_pos, next_dir);
                    if seen.contains(&next) {
                        continue;
                    }
                    seen.insert(next);
                    queue.insert((steps + 1, next));
                }
            }
        }

        None
    }

    fn solve(&self, recursion_level: usize) -> usize {
        let map = self.recursive_maps.get(&'T').unwrap();

        let ([imin, jmin], [imax, jmax]) = map.get_extent();

        let mut min_steps = usize::MAX;
        for i in imin..=imax {
            if let Some(steps) = self.get_steps(
                'T',
                ([i, jmin], Direction::West),
                ([i, jmax], Direction::East),
                recursion_level,
            ) {
                min_steps = usize::min(min_steps, steps);
            }
        }

        min_steps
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

        if let ParserState::ExpectMundaneMap {
            name,
            recursive_map,
            lines,
        } = state
        {
            if !lines.is_empty() {
                let lines = lines.join("\n");
                let mundane_map = lines.parse()?;
                mundane_maps.insert(name, mundane_map);
                recursive_maps.insert(name, recursive_map);
            }
        }

        Database::from_maps(recursive_maps, mundane_maps)
    }
}

fn main() -> Result<()> {
    let db: Database = aoc::io::read_all("data/day12/example")?.parse()?;

    /*for (name, mm) in &db.mundane_maps {
        println!("Room '{}':", name);
        println!("{}", mm.map);
        println!("Distances: {:?}", mm.distances);
    }*/

    let part1 = db.solve(0);

    println!("{}: {}", "Part 1".green(), part1);

    Ok(())
}
