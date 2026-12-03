use std::{collections::HashSet, fmt::Display};

use anyhow::Result;
use aoc::map::ParseMapTile;
use colored::Colorize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Tile;

type Map = aoc::map::Map<[i32; 2], Tile>;

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#")
    }
}

impl ParseMapTile for Tile {
    fn from_char(c: char) -> Option<Self> {
        if c == '#' { Some(Tile) } else { None }
    }
}

fn find_rects(map: &Map) -> (usize, usize) {
    let coords: HashSet<[i32; 2]> = map.data.keys().cloned().collect();
    let mut coords_vec: Vec<[i32; 2]> = coords.iter().cloned().collect();
    coords_vec.sort_unstable();

    // ..A....
    // ....B..
    // .C....#
    // ...D...
    // #....#.
    // ..#....
    // ....#..

    let mut count_aligned = 0;
    let mut count_rotated = 0;
    for (i, &[ia, ja]) in coords_vec.iter().enumerate() {
        for &[ib, jb] in coords_vec.iter().skip(i) {
            // println!("Checking points A({},{}) and B({},{})", ia, ja, ib, jb);
            let di = ib - ia;
            let dj = jb - ja;

            // enforce j to be increasing and i to be non-negative to avoid double counting
            if dj <= 0 || di < 0 {
                continue;
            }

            let ic = ia + dj;
            let jc = ja - di;

            let id = ib + dj;
            let jd = jb - di;

            if !coords.contains(&[ic, jc]) || !coords.contains(&[id, jd]) {
                continue;
            }

            count_rotated += 1;

            if di == 0 {
                // println!(
                //     "Aligned rectangle found: A({},{}) B({},{}) C({},{}) D({},{})",
                //     ia, ja, ib, jb, ic, jc, id, jd
                // );
                count_aligned += 1;
            } else {
                // println!(
                //     "Rotated rectangle found: A({},{}) B({},{}) C({},{}) D({},{}), di={}, dj={}",
                //     ia, ja, ib, jb, ic, jc, id, jd, di, dj
                // );
            }
        }
    }

    (count_aligned, count_rotated)
}

fn main() -> Result<()> {
    //let map: Map = aoc::io::read_all("data/day03/example2")?.parse()?;
    let map: Map = aoc::io::read_all((2026, 3))?.parse()?;

    println!("{}", map);

    let (count_aligned, count_rotated) = find_rects(&map);

    println!("{}: {}", "Part 1".green(), count_aligned);
    println!("{}: {}", "Part 2".green(), count_rotated);

    Ok(())
}
