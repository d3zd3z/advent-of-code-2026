//! Day 6: Obscured Airfield.

use std::collections::{HashMap, HashSet, VecDeque};

type Graph = HashMap<u64, HashSet<u64>>;

fn parse(input: &str) -> Graph {
    let mut g: Graph = HashMap::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (a, rest) = line.split_once('-').expect("missing dash");
        let a: u64 = a.trim().parse().unwrap();
        g.entry(a).or_default();
        for b in rest.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let b: u64 = b.parse().unwrap();
            g.entry(a).or_default().insert(b);
            g.entry(b).or_default().insert(a);
        }
    }
    g
}

fn bfs(g: &Graph, start: u64) -> HashMap<u64, usize> {
    let mut dist = HashMap::new();
    dist.insert(start, 0);
    let mut q = VecDeque::from([start]);
    while let Some(u) = q.pop_front() {
        let d = dist[&u];
        for &v in &g[&u] {
            if !dist.contains_key(&v) {
                dist.insert(v, d + 1);
                q.push_back(v);
            }
        }
    }
    dist
}

/// The centre of an n x n grid (n odd) is the unique node at distance
/// (n-1) from all four corners.
fn part1(g: &Graph) -> u64 {
    let total = g.len();
    let n = (total as f64).sqrt().round() as usize;
    assert_eq!(n * n, total, "node count {total} is not a perfect square");
    assert!(n % 2 == 1, "grid side {n} is even; no unique middle");
    let corners: Vec<u64> = g
        .iter()
        .filter(|(_, adj)| adj.len() == 2)
        .map(|(&k, _)| k)
        .collect();
    assert_eq!(corners.len(), 4, "expected 4 corners");
    let dists: Vec<_> = corners.iter().map(|&c| bfs(g, c)).collect();
    let centres: Vec<u64> = g
        .keys()
        .copied()
        .filter(|k| dists.iter().all(|d| d[k] == n - 1))
        .collect();
    assert_eq!(centres.len(), 1, "centre not unique: {centres:?}");
    centres[0]
}

/// Assign grid coordinates (row, col) to each light, with an arbitrary
/// corner at (0, 0).
fn embed(g: &Graph) -> HashMap<u64, (i64, i64)> {
    let n = (g.len() as f64).sqrt().round() as usize;
    let corners: Vec<u64> = g
        .iter()
        .filter(|(_, adj)| adj.len() == 2)
        .map(|(&k, _)| k)
        .collect();
    let a = corners[0];
    let da = bfs(g, a);
    let b = *corners
        .iter()
        .find(|&&c| da[&c] == n - 1)
        .expect("no adjacent corner");
    let db = bfs(g, b);
    let m = (n - 1) as i64;
    let pos: HashMap<u64, (i64, i64)> = g
        .keys()
        .map(|&k| {
            let (x, y) = (da[&k] as i64, db[&k] as i64);
            assert!((x + y - m) % 2 == 0);
            (k, ((x + y - m) / 2, (x - y + m) / 2))
        })
        .collect();
    // Sanity check: every wire joins grid neighbours.
    for (u, adj) in g {
        for v in adj {
            let (p, q) = (pos[u], pos[v]);
            assert_eq!((p.0 - q.0).abs() + (p.1 - q.1).abs(), 1, "bad embedding");
        }
    }
    pos
}

/// Find the similarity transform (one of 8 orientations, uniform scale,
/// translation) placing lights 1, 2, 3 at the given coordinates, and return
/// where `target` ends up.
fn part2(g: &Graph, anchors: [(f64, f64); 3], target: u64) -> (i64, i64) {
    let pos = embed(g);
    let gp = |id: u64| {
        let (r, c) = pos[&id];
        (r as f64, c as f64)
    };
    let src = [gp(1), gp(2), gp(3)];
    let mut found = Vec::new();
    for m in [
        [1., 0., 0., 1.],
        [0., -1., 1., 0.],
        [-1., 0., 0., -1.],
        [0., 1., -1., 0.],
        [1., 0., 0., -1.],
        [-1., 0., 0., 1.],
        [0., 1., 1., 0.],
        [0., -1., -1., 0.],
    ] {
        let apply = |p: (f64, f64)| (m[0] * p.0 + m[1] * p.1, m[2] * p.0 + m[3] * p.1);
        let d = apply((src[1].0 - src[0].0, src[1].1 - src[0].1));
        let e = (anchors[1].0 - anchors[0].0, anchors[1].1 - anchors[0].1);
        let s = if d.0.abs() > 0.0 { e.0 / d.0 } else { e.1 / d.1 };
        if !(s > 0.0) {
            continue;
        }
        let tf = |p: (f64, f64)| {
            let q = apply(p);
            (
                anchors[0].0 + s * (q.0 - apply(src[0]).0),
                anchors[0].1 + s * (q.1 - apply(src[0]).1),
            )
        };
        let ok = (0..3).all(|i| {
            let q = tf(src[i]);
            (q.0 - anchors[i].0).abs() < 1e-9 && (q.1 - anchors[i].1).abs() < 1e-9
        });
        if ok {
            let q = tf(gp(target));
            found.push((q.0.round() as i64, q.1.round() as i64, s));
        }
    }
    assert_eq!(found.len(), 1, "transform not unique: {found:?}");
    (found[0].0, found[0].1)
}

fn main() {
    let input = aoc::read_input("inputs/day-06a.txt");
    let g = parse(&input);
    println!("Part 1: {}", part1(&g));
    let (x, y) = part2(&g, [(47., 30.), (29., 59.), (56., 35.)], 2026);
    println!("Part 2: {x},{y}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn example_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 6);
    }

    #[test]
    fn example_part2() {
        let g = parse(EXAMPLE);
        assert_eq!(part2(&g, [(11., 20.), (10., 22.), (12., 20.)], 7), (12, 22));
    }
}
