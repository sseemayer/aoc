use std::collections::{BTreeSet, HashSet};
use std::fmt::Display;

use anyhow::{Result, bail};
use aoc::direction::Direction;
use aoc::map::ParseMapTile;
use colored::Colorize;
use strum::{EnumIter, IntoEnumIterator};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, EnumIter, PartialOrd, Ord)]
enum Tile {
    Broken,
    Obstacle,
    Vertical,
    Horizontal,
    CornerNW,
    CornerNE,
    CornerSW,
    CornerSE,
}

type Map = aoc::map::Map<[i32; 2], Tile>;

impl ParseMapTile for Tile {
    fn from_char(c: char) -> Option<Self> {
        match c {
            '.' => Some(Tile::Broken),
            '#' => Some(Tile::Obstacle),
            '|' => Some(Tile::Vertical),
            '-' => Some(Tile::Horizontal),
            'F' => Some(Tile::CornerNW),
            '7' => Some(Tile::CornerNE),
            'L' => Some(Tile::CornerSW),
            'J' => Some(Tile::CornerSE),
            _ => None,
        }
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Tile::Broken => write!(f, "{}", "░"),
            Tile::Obstacle => write!(f, "{}", "█"),
            Tile::Vertical => write!(f, "{}", "│".green()),
            Tile::Horizontal => write!(f, "{}", "-".green()),
            Tile::CornerNW => write!(f, "{}", "┌".green()),
            Tile::CornerNE => write!(f, "{}", "┐".green()),
            Tile::CornerSW => write!(f, "{}", "└".green()),
            Tile::CornerSE => write!(f, "{}", "┘".green()),
        }
    }
}

impl Tile {
    fn to_connections(&self) -> &'static [Direction] {
        match self {
            Tile::Broken | Tile::Obstacle => &[],
            Tile::Vertical => &[Direction::North, Direction::South],
            Tile::Horizontal => &[Direction::East, Direction::West],
            Tile::CornerNW => &[Direction::South, Direction::East],
            Tile::CornerNE => &[Direction::South, Direction::West],
            Tile::CornerSW => &[Direction::North, Direction::East],
            Tile::CornerSE => &[Direction::North, Direction::West],
        }
    }

    fn for_connections(connections: &[(Direction, bool)]) -> BTreeSet<Tile> {
        Tile::iter()
            .filter(|tile| {
                if tile == &Tile::Broken || tile == &Tile::Obstacle {
                    return false;
                }
                connections
                    .iter()
                    .all(|(dir, required)| tile.to_connections().contains(dir) == *required)
            })
            .collect()
    }

    fn print_time(&self) -> usize {
        match self {
            Tile::Broken => 0,
            Tile::Obstacle => 0,
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::CornerNW => 5,
            Tile::CornerNE => 7,
            Tile::CornerSW => 11,
            Tile::CornerSE => 13,
        }
    }
}

fn neighbor_pos([i, j]: [i32; 2], dir: Direction) -> [i32; 2] {
    let [di, dj] = dir.dpos();
    [i + di, j + dj]
}

fn tiles_matching_neighbors(mut neighbor: impl FnMut(usize, Direction) -> Tile) -> BTreeSet<Tile> {
    let connections: Vec<_> = Direction::iter()
        .enumerate()
        .filter_map(|(index, dir)| {
            let tile = neighbor(index, dir);
            (tile != Tile::Broken).then(|| (dir, tile.to_connections().contains(&dir.reverse())))
        })
        .collect();
    Tile::for_connections(&connections)
}

fn possible_tiles(map: &Map, pos: [i32; 2]) -> BTreeSet<Tile> {
    tiles_matching_neighbors(|_, dir| *map.get(&neighbor_pos(pos, dir)).unwrap_or(&Tile::Obstacle))
}

fn propagate_constraints(map: &mut Map, mut todo: BTreeSet<[i32; 2]>) -> BTreeSet<[i32; 2]> {
    let mut changed: BTreeSet<[i32; 2]> = BTreeSet::new();

    while let Some(pos) = todo.pop_first() {
        // see if the broken tile can be unambiguously fixed

        let possible_tiles = possible_tiles(map, pos);

        if possible_tiles.len() == 1 {
            let new_tile = possible_tiles.iter().next().unwrap();
            map.set(pos, *new_tile);
            changed.insert(pos);

            for dir in Direction::iter() {
                let neighbor_pos = neighbor_pos(pos, dir);
                if let Some(&Tile::Broken) = map.get(&neighbor_pos) {
                    todo.insert(neighbor_pos);
                }
            }
        }
    }

    changed
}

// Every unchanged component must already have been checked and found open.
// The initial call therefore supplies every pipe; later calls supply every new pipe.
fn is_solution(map: &Map, changed: &[[i32; 2]], pipe_count: usize) -> Option<bool> {
    let mut seen = HashSet::new();
    let mut todo = Vec::new();

    for &pos in changed {
        let tile = map.get(&pos).expect("changed position must be on the map");
        // Check incoming connections too, including those not present on this tile.
        for dir in Direction::iter() {
            let neighbor = map.get(&neighbor_pos(pos, dir)).unwrap_or(&Tile::Obstacle);
            if *neighbor != Tile::Broken
                && tile.to_connections().contains(&dir)
                    != neighbor.to_connections().contains(&dir.reverse())
            {
                return Some(false);
            }
        }
    }

    for &pos in changed {
        if seen.contains(&pos) {
            continue;
        }

        let mut component_size = 0;
        let mut open = false;
        todo.push(pos);
        while let Some(current) = todo.pop() {
            if !seen.insert(current) {
                continue;
            }
            component_size += 1;
            let tile = map.get(&current).unwrap();
            for &dir in tile.to_connections() {
                let neighbor_pos = neighbor_pos(current, dir);
                let neighbor = map.get(&neighbor_pos).unwrap_or(&Tile::Obstacle);
                if *neighbor == Tile::Broken {
                    open = true;
                } else if !neighbor.to_connections().contains(&dir.reverse()) {
                    return Some(false);
                } else if !seen.contains(&neighbor_pos) {
                    todo.push(neighbor_pos);
                }
            }
        }

        if !open {
            return Some(component_size == pipe_count && map.find_one(&Tile::Broken).is_none());
        }
    }

    None
}

struct Assignment {
    pos: usize,
    union_checkpoint: usize,
    components: usize,
}

struct Search {
    tiles: Vec<Tile>,
    neighbors: Vec<[usize; 4]>,
    // Order broken tiles by the number of possible shapes, so forced and
    // impossible tiles come first.
    frontier: BTreeSet<(usize, usize)>,
    domains: Vec<Option<BTreeSet<Tile>>>,
    parent: Vec<usize>,
    size: Vec<usize>,
    unions: Vec<(usize, usize, usize)>,
    components: usize,
    assignments: Vec<Assignment>,
}

impl Search {
    fn new(map: &Map) -> Self {
        let ([min_i, min_j], [max_i, max_j]) = map.get_extent();
        let height = (max_i - min_i + 1) as usize;
        let width = (max_j - min_j + 1) as usize;
        let n = height * width;
        let tiles: Vec<_> = map
            .to_vecs()
            .into_iter()
            .flatten()
            .map(|tile| tile.unwrap_or(Tile::Obstacle))
            .collect();
        let mut neighbors = vec![[usize::MAX; 4]; n];
        for i in 0..height {
            for j in 0..width {
                let pos = i * width + j;
                for (d, dir) in Direction::iter().enumerate() {
                    let [ni, nj] = neighbor_pos([i as i32, j as i32], dir);
                    if ni >= 0 && ni < height as i32 && nj >= 0 && nj < width as i32 {
                        neighbors[pos][d] = ni as usize * width + nj as usize;
                    }
                }
            }
        }

        let mut search = Self {
            components: tiles
                .iter()
                .filter(|tile| !tile.to_connections().is_empty())
                .count(),
            tiles,
            neighbors,
            frontier: BTreeSet::new(),
            domains: vec![None; n],
            parent: (0..n).collect(),
            size: vec![1; n],
            unions: Vec::new(),
            assignments: Vec::new(),
        };

        // The initial map has already been checked for reciprocal connections.
        for pos in 0..n {
            for (d, dir) in Direction::iter().enumerate() {
                let neighbor = search.neighbors[pos][d];
                if search.tiles[pos].to_connections().contains(&dir)
                    && neighbor != usize::MAX
                    && neighbor > pos
                    && !search.tiles[neighbor].to_connections().is_empty()
                {
                    search.join(pos, neighbor);
                }
            }
        }
        search.unions.clear();
        for pos in 0..n {
            search.refresh(pos);
        }
        search
    }

    fn root(&self, mut pos: usize) -> usize {
        while self.parent[pos] != pos {
            pos = self.parent[pos];
        }
        pos
    }

    // Union by size without path compression, so it can be rolled back.
    // Returns false if the new connection closes a cycle.
    fn join(&mut self, a: usize, b: usize) -> bool {
        let mut a = self.root(a);
        let mut b = self.root(b);
        if a == b {
            return false;
        }
        if self.size[a] < self.size[b] {
            std::mem::swap(&mut a, &mut b);
        }
        self.unions.push((b, a, self.size[a]));
        self.parent[b] = a;
        self.size[a] += self.size[b];
        self.components -= 1;
        true
    }

    fn options(&self, pos: usize) -> BTreeSet<Tile> {
        tiles_matching_neighbors(|index, _| {
            let neighbor = self.neighbors[pos][index];
            if neighbor == usize::MAX {
                Tile::Obstacle
            } else {
                self.tiles[neighbor]
            }
        })
    }

    fn refresh(&mut self, pos: usize) {
        if let Some(choices) = self.domains[pos].take() {
            self.frontier.remove(&(choices.len(), pos));
        }
        if self.tiles[pos] == Tile::Broken {
            let choices = self.options(pos);
            self.frontier.insert((choices.len(), pos));
            self.domains[pos] = Some(choices);
        }
    }

    fn refresh_around(&mut self, pos: usize) {
        self.refresh(pos);
        for neighbor in self.neighbors[pos] {
            if neighbor != usize::MAX {
                self.refresh(neighbor);
            }
        }
    }

    // The chosen shape matches all fixed neighbors. Returns true if it closes a loop.
    fn assign(&mut self, pos: usize, tile: Tile) -> bool {
        self.assignments.push(Assignment {
            pos,
            union_checkpoint: self.unions.len(),
            components: self.components,
        });
        self.tiles[pos] = tile;
        self.components += 1;
        let mut closed = false;
        for (d, dir) in Direction::iter().enumerate() {
            let neighbor = self.neighbors[pos][d];
            if tile.to_connections().contains(&dir)
                && neighbor != usize::MAX
                && !self.tiles[neighbor].to_connections().is_empty()
                && !self.join(pos, neighbor)
            {
                closed = true;
            }
        }
        self.refresh_around(pos);
        closed
    }

    fn rollback(&mut self, checkpoint: usize) {
        while self.assignments.len() > checkpoint {
            let assignment = self.assignments.pop().unwrap();
            while self.unions.len() > assignment.union_checkpoint {
                let (child, parent, old_size) = self.unions.pop().unwrap();
                self.parent[child] = child;
                self.size[parent] = old_size;
            }
            self.components = assignment.components;
            self.tiles[assignment.pos] = Tile::Broken;
            self.refresh_around(assignment.pos);
        }
    }

    fn solve(&mut self) -> bool {
        let Some(&(count, pos)) = self.frontier.first() else {
            return false;
        };
        if count == 0 {
            return false;
        }
        let choices = self.domains[pos].clone().unwrap();
        for tile in choices {
            let checkpoint = self.assignments.len();
            let closed = self.assign(pos, tile);
            if (closed && self.components == 1 && self.frontier.is_empty())
                || (!closed && self.solve())
            {
                return true;
            }
            self.rollback(checkpoint);
        }
        false
    }
}

fn explore_solutions(mut map: Map) -> Option<Map> {
    let pipes = map.find_all_where(|_, tile| !tile.to_connections().is_empty());
    match is_solution(&map, &pipes, pipes.len()) {
        Some(true) => return Some(map),
        Some(false) => return None,
        None => {}
    }

    let mut search = Search::new(&map);
    let solved = search.solve();
    if !solved {
        return None;
    }

    let ([min_i, min_j], [_max_i, max_j]) = map.get_extent();
    let width = (max_j - min_j + 1) as usize;
    for assignment in search.assignments {
        let pos = assignment.pos;
        map.set(
            [min_i + (pos / width) as i32, min_j + (pos % width) as i32],
            search.tiles[pos],
        );
    }
    Some(map)
}

fn score(map: &Map) -> usize {
    map.data
        .iter()
        .map(|(&[i, j], tile)| {
            let factor = 1 + i as usize + 1000 * j as usize;
            factor * tile.print_time()
        })
        .sum()
}

fn main() -> Result<()> {
    //let mut map: Map = aoc::io::read_all("data/day09/example")?.parse()?;
    //let mut map: Map = aoc::io::read_all("data/day09/example3")?.parse()?;
    let mut map: Map = aoc::io::read_all((2026, 9))?.parse()?;

    //println!("Map:\n{}", map);

    let todo: BTreeSet<[i32; 2]> = map.find_all(&Tile::Broken).into_iter().collect();
    propagate_constraints(&mut map, todo);

    //println!("Map:\n{}", map);

    println!("{}: {}", "Part 1".green(), score(&map));

    if let Some(map) = explore_solutions(map) {
        //println!("Map:\n{}", map);
        println!("{}: {}", "Part 2".green(), score(&map));
    } else {
        bail!("No solution found");
    }

    Ok(())
}
