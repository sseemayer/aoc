use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
};

use anyhow::{Context, Error, Result};
use colored::Colorize;

#[derive(Debug, Clone)]
struct Graph {
    nodes: HashSet<usize>,
    edges_out: HashMap<usize, HashSet<usize>>,
    edges_in: HashMap<usize, HashSet<usize>>,
}

impl FromStr for Graph {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let mut nodes = HashSet::new();
        let mut edges_out = HashMap::new();
        let mut edges_in = HashMap::new();

        for line in s.lines() {
            let (from, to) = line.split_once("-").context("Invalid edge format")?;

            let from: usize = from.parse().context("Invalid node format")?;

            let tos = to
                .split(",")
                .map(|s| s.parse::<usize>().context("Invalid node format"))
                .collect::<Result<HashSet<_>, _>>()?;

            let eo = edges_out.entry(from).or_insert_with(HashSet::new);
            eo.extend(tos.iter().copied());
            nodes.insert(from);

            for to in tos {
                let ei = edges_in.entry(to).or_insert_with(HashSet::new);
                ei.insert(from);
                nodes.insert(to);
            }
        }

        Ok(Graph {
            nodes,
            edges_out,
            edges_in,
        })
    }
}

impl Graph {
    fn degree(&self, node: usize) -> usize {
        self.edges_out.get(&node).map_or(0, |edges| edges.len())
            + self.edges_in.get(&node).map_or(0, |edges| edges.len())
    }

    fn iter_neighbors(&self, node: usize) -> impl Iterator<Item = usize> + '_ {
        let out_edges = self
            .edges_out
            .get(&node)
            .map_or_else(HashSet::new, |edges| edges.clone());
        let in_edges = self
            .edges_in
            .get(&node)
            .map_or_else(HashSet::new, |edges| edges.clone());

        out_edges.into_iter().chain(in_edges.into_iter())
    }

    fn remove(&mut self, node: usize) {
        if let Some(edges) = self.edges_out.remove(&node) {
            for to in edges {
                if let Some(in_edges) = self.edges_in.get_mut(&to) {
                    in_edges.remove(&node);
                }
            }
        }

        if let Some(edges) = self.edges_in.remove(&node) {
            for from in edges {
                if let Some(out_edges) = self.edges_out.get_mut(&from) {
                    out_edges.remove(&node);
                }
            }
        }

        self.nodes.remove(&node);
    }

    fn peel(&mut self) -> Vec<usize> {
        let mut to_remove = Vec::new();

        for &node in &self.nodes {
            if self.degree(node) < 4 {
                to_remove.push(node);
            }
        }

        for node in &to_remove {
            self.remove(*node);
        }

        to_remove
    }

    fn find_center(&self) -> Vec<usize> {
        let mut graph = self.clone();

        let mut last_removed = Vec::new();
        loop {
            let removed = graph.peel();
            if removed.is_empty() {
                break;
            }
            last_removed = removed;
        }

        last_removed
    }
}

fn find_coordinates(graph: &Graph, node: usize) -> (isize, isize) {
    let mut corners: Vec<usize> = graph
        .nodes
        .iter()
        .filter(|&&n| graph.degree(n) == 2)
        .copied()
        .collect::<Vec<_>>();

    corners.sort();

    //println!("Corners: {:?}", corners);

    let mut id_to_coord: HashMap<usize, (isize, isize)> = HashMap::new();
    let mut coord_to_id: HashMap<(isize, isize), usize> = HashMap::new();

    // Pick arbitrary corner as origin (0, 0)
    let mut current = corners[0];
    id_to_coord.insert(current, (0, 0));
    coord_to_id.insert((0, 0), current);
    //println!("C {}\t0\t0", current);

    let mut x = 1;
    let mut xdir = 1;
    let mut y = 0;
    let mut is_extending = true;
    'outer: loop {
        let mut neighbors = graph.iter_neighbors(current).collect::<Vec<_>>();
        neighbors.sort();

        for neighbor in neighbors {
            if id_to_coord.contains_key(&neighbor) {
                continue;
            }

            // count neighbors of neighbor
            let mut known_neighbors = 0;
            let mut unknown_neighbors = 0;
            let mut last_unknown_neighbor = None;
            for non in graph.iter_neighbors(neighbor) {
                if id_to_coord.contains_key(&non) {
                    known_neighbors += 1;
                } else {
                    unknown_neighbors += 1;
                    last_unknown_neighbor = Some(non);
                }
            }

            if unknown_neighbors == 2 && (y == 0 || known_neighbors == 2) {
                // we are walking along the edge
                id_to_coord.insert(neighbor, (x, y));
                coord_to_id.insert((x, y), neighbor);
                //println!("R {}\t{}\t{}", neighbor, x, y);

                current = neighbor;
                x += xdir;
                is_extending = true;
                continue 'outer;
            } else if unknown_neighbors == 1 && is_extending && (y == 0 || known_neighbors == 2) {
                // we are at a corner, move to next row
                id_to_coord.insert(neighbor, (x, y));
                coord_to_id.insert((x, y), neighbor);

                //println!("C {}\t{}\t{}", neighbor, x, y);

                y += 1;
                xdir = -xdir;

                current = last_unknown_neighbor.expect("There should be a last unknown neighbor");
                id_to_coord.insert(current, (x, y));
                coord_to_id.insert((x, y), current);
                //println!("N {}\t{}\t{}", current, x, y);

                x += xdir;
                is_extending = false;

                continue 'outer;
            } else if unknown_neighbors == 1 && !is_extending {
                // last row
                id_to_coord.insert(neighbor, (x, y));
                coord_to_id.insert((x, y), neighbor);
                //println!("L {}\t{}\t{}", neighbor, x, y);

                current = neighbor;
                x += xdir;
                continue 'outer;
            } else if unknown_neighbors == 0 && !is_extending {
                // last row, last node
                id_to_coord.insert(neighbor, (x, y));
                coord_to_id.insert((x, y), neighbor);
                //println!("F {}\t{}\t{}", neighbor, x, y);

                break 'outer;
            }
        }
        panic!("hit a dead end @ {} ", current);
    }

    //let xmax = id_to_coord.values().map(|(x, _)| *x).max().unwrap();
    //let ymax = id_to_coord.values().map(|(_, y)| *y).max().unwrap();

    //for y in 0..=ymax {
    //    for x in 0..=xmax {
    //        if let Some(&id) = coord_to_id.get(&(x, y)) {
    //            print!(
    //                "{:>4} ",
    //                if id == node {
    //                    id.to_string().green()
    //                } else if corners.contains(&id) {
    //                    id.to_string().blue()
    //                } else if id < 4 {
    //                    id.to_string().yellow().bold()
    //                } else {
    //                    id.to_string().normal()
    //                }
    //            );
    //        } else {
    //            print!("    ");
    //        }
    //    }
    //    println!();
    //}

    let mut known: HashMap<usize, (isize, isize)> = HashMap::new();
    known.insert(1, (47, 30));
    known.insert(2, (29, 59));
    known.insert(3, (56, 35));

    // Express the target point in the basis formed by ids 2 and 3 relative to id 1,
    // then apply the same affine combination to their known coordinates.
    let p1 = id_to_coord[&1];
    let p2 = id_to_coord[&2];
    let p3 = id_to_coord[&3];
    let q1 = known[&1];
    let q2 = known[&2];
    let q3 = known[&3];

    let (dx2, dy2) = (p2.0 - p1.0, p2.1 - p1.1);
    let (dx3, dy3) = (p3.0 - p1.0, p3.1 - p1.1);
    let determinant = dx2 * dy3 - dx3 * dy2;
    assert_ne!(determinant, 0, "ids 1, 2, and 3 must not be collinear");

    // use the affine transformation to transform the target node's coordinates
    let target = id_to_coord[&node];
    let (relative_x, relative_y) = (target.0 - p1.0, target.1 - p1.1);
    let alpha = (relative_x * dy3 - dx3 * relative_y) as f64 / determinant as f64;
    let beta = (dx2 * relative_y - relative_x * dy2) as f64 / determinant as f64;

    let transformed_x =
        (q1.0 as f64 + alpha * (q2.0 - q1.0) as f64 + beta * (q3.0 - q1.0) as f64).round() as isize;

    let transformed_y =
        (q1.1 as f64 + alpha * (q2.1 - q1.1) as f64 + beta * (q3.1 - q1.1) as f64).round() as isize;

    (transformed_x, transformed_y)
}

fn main() -> Result<()> {
    //let mut graph: Graph = aoc::io::read_all("data/day06/example")?.parse()?;
    let graph: Graph = aoc::io::read_all((2026, 6))?.parse()?;

    let center = graph.find_center();
    println!(
        "{}: {}",
        "Part 1".green(),
        center
            .iter()
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );

    let coordinates = find_coordinates(&graph, 2026);

    println!("{}: {},{}", "Part 2".green(), coordinates.0, coordinates.1);

    Ok(())
}
