//! Day 6: Obscured Airfield — a square grid of lights whose orthogonal wire
//! connections are given as an adjacency list. Part 1 asks for the ID of the
//! light exactly in the middle of the grid. Part 2 fixes the grid's orientation
//! (and position) by placing lights 1, 2, 3 at given coordinates, then asks for
//! the coordinates of light 2026.
//!
//! Strategy: the connections form an `n x n` grid graph. Reconstruct a
//! coordinate for every light by breadth-first search from a corner. The
//! embedding is only determined up to the square's eight symmetries, which is
//! fine for part 1 (the center is symmetry-invariant). For part 2, try all
//! eight symmetries plus the translation forced by light 1's anchor, and keep
//! the one that also lands lights 2 and 3 on their anchors.

use std::collections::{HashMap, HashSet, VecDeque};

/// Parse the manual into an undirected adjacency map (deduplicated).
fn parse(input: &str) -> HashMap<u32, HashSet<u32>> {
    let mut adj: HashMap<u32, HashSet<u32>> = HashMap::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (a, rest) = line.split_once('-').expect("bad line");
        let a: u32 = a.trim().parse().expect("bad light id");
        adj.entry(a).or_default();
        for b in rest.split(',') {
            let b: u32 = b.trim().parse().expect("bad light id");
            adj.entry(b).or_default();
            adj.get_mut(&a).unwrap().insert(b);
            adj.get_mut(&b).unwrap().insert(a);
        }
    }
    adj
}

/// Reconstruct grid coordinates for every light, returning the coordinate map
/// and the side length `n`. Coordinates are assigned by BFS from a corner
/// `(0,0)`: a node's BFS distance equals `x + y`, so its neighbours one layer
/// closer to the corner (its "predecessors") already have coordinates and pin
/// it down. The result is fixed only up to the square's eight symmetries.
fn embed(adj: &HashMap<u32, HashSet<u32>>) -> (HashMap<u32, (usize, usize)>, usize) {
    let count = adj.len();
    let n = (count as f64).sqrt() as usize;
    assert_eq!(n * n, count, "light count is not a perfect square");

    // A square grid has exactly four degree-2 corners.
    let mut corners: Vec<u32> = adj
        .iter()
        .filter(|(_, nb)| nb.len() == 2)
        .map(|(&id, _)| id)
        .collect();
    corners.sort();
    assert_eq!(corners.len(), 4, "expected four corners");
    let c0 = corners[0];

    // BFS distances from the corner, recording visit order (nondecreasing dist).
    let mut dist: HashMap<u32, usize> = HashMap::new();
    let mut order: Vec<u32> = Vec::new();
    let mut queue = VecDeque::new();
    dist.insert(c0, 0);
    queue.push_back(c0);
    while let Some(u) = queue.pop_front() {
        order.push(u);
        for &v in &adj[&u] {
            if !dist.contains_key(&v) {
                dist.insert(v, dist[&u] + 1);
                queue.push_back(v);
            }
        }
    }
    assert_eq!(order.len(), count, "grid is not connected");

    let mut coord: HashMap<u32, (usize, usize)> = HashMap::new();
    coord.insert(c0, (0, 0));
    // The corner's two neighbours lie along the two edges: fix an orientation.
    let mut cn: Vec<u32> = adj[&c0].iter().copied().collect();
    cn.sort();
    coord.insert(cn[0], (1, 0));
    coord.insert(cn[1], (0, 1));

    for &u in &order {
        if coord.contains_key(&u) {
            continue;
        }
        let d = dist[&u];
        let preds: Vec<(usize, usize)> = adj[&u]
            .iter()
            .filter(|&&v| dist[&v] == d - 1)
            .map(|&v| coord[&v])
            .collect();
        let c = match preds.len() {
            // Interior light: predecessors are (x-1,y) and (x,y-1).
            2 => {
                let (x1, y1) = preds[0];
                let (x2, y2) = preds[1];
                (x1.max(x2), y1.max(y2))
            }
            // Boundary light: continue along the row/column from the corner.
            1 => {
                let (px, py) = preds[0];
                if py == 0 {
                    (px + 1, 0)
                } else {
                    assert_eq!(px, 0);
                    (0, py + 1)
                }
            }
            _ => panic!("unexpected predecessor count for light {u}"),
        };
        coord.insert(u, c);
    }

    // Sanity-check the embedding: every coordinate is unique and in range, and
    // every wire joins lights exactly one orthogonal step apart.
    let mut seen = HashSet::new();
    for (&u, &(x, y)) in &coord {
        assert!(x < n && y < n, "coordinate out of range");
        assert!(seen.insert((x, y)), "duplicate coordinate");
        for &v in &adj[&u] {
            let (vx, vy) = coord[&v];
            let dx = (x as i32 - vx as i32).abs();
            let dy = (y as i32 - vy as i32).abs();
            assert_eq!(dx + dy, 1, "wire is not an orthogonal unit step");
        }
    }

    (coord, n)
}

fn part1(input: &str) -> u32 {
    let (coord, n) = embed(&parse(input));
    assert!(n % 2 == 1, "grid has no single middle light");
    let mid = n / 2;
    let (&id, _) = coord
        .iter()
        .find(|&(_, &(x, y))| x == mid && y == mid)
        .expect("no light at the center");
    id
}

/// Place the embedded grid in the plane so that each anchor light lands on its
/// target coordinate, then return the query light's coordinates.
///
/// The embedding is only known up to the square's eight symmetries (four
/// rotations, each optionally reflected). For each symmetry, the translation
/// is forced by the first anchor; keep the symmetry that satisfies every
/// anchor. Three non-collinear anchors determine the placement uniquely.
fn orient(
    coord: &HashMap<u32, (usize, usize)>,
    n: usize,
    anchors: &[(u32, (i64, i64))],
    query: u32,
) -> (i64, i64) {
    let m = (n - 1) as i64;
    let symmetries: [fn(i64, i64, i64) -> (i64, i64); 8] = [
        |x, y, _| (x, y),
        |x, y, m| (m - x, y),
        |x, y, m| (x, m - y),
        |x, y, m| (m - x, m - y),
        |x, y, _| (y, x),
        |x, y, m| (m - y, x),
        |x, y, m| (y, m - x),
        |x, y, m| (m - y, m - x),
    ];
    let pos = |s: fn(i64, i64, i64) -> (i64, i64), id: u32| {
        let (x, y) = coord[&id];
        s(x as i64, y as i64, m)
    };
    let mut matches = Vec::new();
    for s in symmetries {
        let (ax, ay) = anchors[0].1;
        let (px, py) = pos(s, anchors[0].0);
        let (tx, ty) = (ax - px, ay - py);
        if anchors.iter().all(|&(id, (gx, gy))| {
            let (x, y) = pos(s, id);
            x + tx == gx && y + ty == gy
        }) {
            let (x, y) = pos(s, query);
            matches.push((x + tx, y + ty));
        }
    }
    assert_eq!(matches.len(), 1, "anchors do not fix a unique orientation");
    matches[0]
}

fn part2(input: &str) -> (i64, i64) {
    let (coord, n) = embed(&parse(input));
    let anchors = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    orient(&coord, n, &anchors, 2026)
}

fn main() {
    let input = aoc::read_input("inputs/day-06a.txt");
    println!("Part 1: {}", part1(&input));
    let (x, y) = part2(&input);
    println!("Part 2: {x},{y}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";

    #[test]
    fn example_center() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    /// Manual for an `n x n` grid whose light at `(x,y)` has the given ID;
    /// each light lists only its right and down neighbours.
    fn grid_manual(n: usize, id: impl Fn(usize, usize) -> u32) -> String {
        let mut lines = Vec::new();
        for y in 0..n {
            for x in 0..n {
                let mut nb = Vec::new();
                if x + 1 < n {
                    nb.push(id(x + 1, y));
                }
                if y + 1 < n {
                    nb.push(id(x, y + 1));
                }
                if !nb.is_empty() {
                    let nb: Vec<String> = nb.iter().map(|v| v.to_string()).collect();
                    lines.push(format!("{}-{}", id(x, y), nb.join(",")));
                }
            }
        }
        lines.join("\n")
    }

    /// Build a known 5x5 grid with scrambled IDs and confirm the center is
    /// recovered regardless of how the lights are numbered.
    #[test]
    fn synthetic_grid() {
        // A scrambled-but-bijective labelling: row-major index times 7 (mod 25).
        let id = |x: usize, y: usize| -> u32 { (((x + 5 * y) * 7) % 25) as u32 + 100 };
        assert_eq!(part1(&grid_manual(5, id)), id(2, 2));
    }

    #[test]
    fn example_orientation() {
        let (coord, n) = embed(&parse(EXAMPLE));
        let anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
        assert_eq!(orient(&coord, n, &anchors, 7), (12, 22));
    }

    /// Scrambled 5x5 grid placed by a known reflection+rotation+translation;
    /// the anchors must recover that placement for any query light.
    #[test]
    fn synthetic_orientation() {
        let n = 5usize;
        let id = |x: usize, y: usize| -> u32 { (((x + 5 * y) * 7) % 25) as u32 + 1 };
        let input = grid_manual(n, id);
        let (coord, nn) = embed(&parse(&input));
        // True placement: (x,y) -> (4-y, x) + (10,20).
        let place = |x: usize, y: usize| -> (i64, i64) { (14 - y as i64, x as i64 + 20) };
        let mut truepos = HashMap::new();
        for y in 0..n {
            for x in 0..n {
                truepos.insert(id(x, y), (x, y));
            }
        }
        let anchors: Vec<(u32, (i64, i64))> = [1u32, 2, 3]
            .iter()
            .map(|&l| {
                let (x, y) = truepos[&l];
                (l, place(x, y))
            })
            .collect();
        for query in 1..=25u32 {
            let (x, y) = truepos[&query];
            assert_eq!(orient(&coord, nn, &anchors, query), place(x, y));
        }
    }
}