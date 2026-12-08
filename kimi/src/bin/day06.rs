//! Day 6: Obscured Airfield
//!
//! The instruction manual describes the wires of a large square grid of
//! lights: an undirected graph that is exactly an N x N grid. We need the
//! ID of the light in the exact middle.
//!
//! Approach: corners of the grid are the only nodes of degree 2. The centre
//! of an N x N grid (N odd) is the unique node whose maximum graph distance
//! to the four corners is minimal (it equals N-1 there: the Manhattan
//! distance from the centre to any corner is (N-1)/2 + (N-1)/2). So: find
//! the four corners, BFS from each, and pick the node minimizing the max
//! distance to a corner.

use std::collections::{HashMap, HashSet, VecDeque};

/// Build the undirected adjacency map from the instruction manual.
fn parse_graph(input: &str) -> HashMap<u64, HashSet<u64>> {
    let mut adj: HashMap<u64, HashSet<u64>> = HashMap::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (src, dsts) = line
            .split_once('-')
            .unwrap_or_else(|| panic!("bad line: {line}"));
        let src: u64 = src.trim().parse().unwrap();
        adj.entry(src).or_default();
        for d in dsts.split(',') {
            let dst: u64 = d.trim().parse().unwrap();
            adj.entry(src).or_default().insert(dst);
            adj.entry(dst).or_default().insert(src);
        }
    }
    adj
}

/// BFS distances from `start` to every reachable node.
fn bfs(adj: &HashMap<u64, HashSet<u64>>, start: u64) -> HashMap<u64, u64> {
    let mut dist = HashMap::new();
    let mut queue = VecDeque::new();
    dist.insert(start, 0u64);
    queue.push_back(start);
    while let Some(u) = queue.pop_front() {
        let d = dist[&u];
        for &v in &adj[&u] {
            if !dist.contains_key(&v) {
                dist.insert(v, d + 1);
                queue.push_back(v);
            }
        }
    }
    dist
}

/// ID of the light exactly in the middle of the grid.
fn middle_light(input: &str) -> u64 {
    let adj = parse_graph(input);
    let n_nodes = adj.len();
    let side = (n_nodes as f64).sqrt().round() as usize;
    assert_eq!(
        side * side,
        n_nodes,
        "expected a square grid, got {n_nodes} nodes"
    );

    // The four corners are the only nodes with exactly two neighbours.
    let corners: Vec<u64> = adj
        .iter()
        .filter(|(_, nb)| nb.len() == 2)
        .map(|(&id, _)| id)
        .collect();
    assert_eq!(corners.len(), 4, "expected 4 corners, got {corners:?}");

    // BFS from every corner; the centre minimizes the max corner distance.
    let dists: Vec<HashMap<u64, u64>> = corners.iter().map(|&c| bfs(&adj, c)).collect();
    let (&mid, worst) = adj
        .keys()
        .map(|id| {
            let worst = dists.iter().map(|d| d[id]).max().unwrap();
            (id, worst)
        })
        .min_by_key(|&(_, worst)| worst)
        .unwrap();
    // Sanity: for an odd-sided grid the centre is at distance side-1 from
    // every corner and is unique.
    assert_eq!(side % 2, 1, "expected an odd-sided grid, side = {side}");
    assert_eq!(worst as usize, side - 1, "unexpected centre distance");
    let ties = adj
        .keys()
        .filter(|id| dists.iter().map(|d| d[id]).max().unwrap() == worst)
        .count();
    assert_eq!(ties, 1, "centre not unique");
    mid
}

/// Assign grid coordinates (in `[0, side)²`) to every light, in some
/// arbitrary rotation/reflection of the true layout. Uses two corners
/// adjacent to a reference corner: with `A` at `(0,0)`, `B` at `(side-1,0)`
/// and `C` at `(0,side-1)`, a node at `(i,j)` satisfies `dA = i+j`,
/// `dB = (side-1-i)+j` and `dC = i+(side-1-j)`.
fn embed(adj: &HashMap<u64, HashSet<u64>>) -> HashMap<u64, (i64, i64)> {
    let n_nodes = adj.len();
    let side = (n_nodes as f64).sqrt().round() as usize;
    assert_eq!(side * side, n_nodes, "expected a square grid");

    let corners: Vec<u64> = adj
        .iter()
        .filter(|(_, nb)| nb.len() == 2)
        .map(|(&id, _)| id)
        .collect();
    assert_eq!(corners.len(), 4, "expected 4 corners");

    let a = corners[0];
    let da = bfs(adj, a);
    // The two corners at distance side-1 from A are its neighbours along the
    // two grid edges; the fourth corner is diagonally opposite.
    let near: Vec<u64> = corners[1..]
        .iter()
        .copied()
        .filter(|c| da[c] as usize == side - 1)
        .collect();
    assert_eq!(near.len(), 2, "expected 2 corners adjacent to {a}");
    let (db, dc) = (bfs(adj, near[0]), bfs(adj, near[1]));

    let s = side as i64 - 1;
    adj.keys()
        .map(|&id| {
            let i = (da[&id] as i64 - db[&id] as i64 + s) / 2;
            let j = (da[&id] as i64 - dc[&id] as i64 + s) / 2;
            assert!((0..=s).contains(&i) && (0..=s).contains(&j));
            (id, (i, j))
        })
        .collect()
}

/// One of the eight orthogonal symmetries of the grid (rotations and
/// reflections): maps `(x, y)` to `(sx * u, sy * v)` where `(u, v)` is
/// `(x, y)` or `(y, x)` when `swap`.
#[derive(Clone, Copy)]
struct Sym {
    swap: bool,
    sx: i64,
    sy: i64,
}

impl Sym {
    fn apply(&self, (x, y): (i64, i64)) -> (i64, i64) {
        let (u, v) = if self.swap { (y, x) } else { (x, y) };
        (self.sx * u, self.sy * v)
    }

    fn all() -> Vec<Sym> {
        [false, true]
            .into_iter()
            .flat_map(|swap| {
                [1, -1].into_iter().flat_map(move |sx| {
                    [1, -1].into_iter().map(move |sy| Sym { swap, sx, sy })
                })
            })
            .collect()
    }
}

/// Part 2: orient the grid so the anchor lights land on their given
/// coordinates, then return the coordinates of `query` as `"x,y"`.
fn part2(input: &str, anchors: [(u64, i64, i64); 3], query: u64) -> String {
    let adj = parse_graph(input);
    let coords = embed(&adj);

    // Find the unique symmetry + translation fitting all three anchors.
    let fits: Vec<(Sym, (i64, i64))> = Sym::all()
        .into_iter()
        .filter_map(|m| {
            let p = m.apply(coords[&anchors[0].0]);
            let t = (anchors[0].1 - p.0, anchors[0].2 - p.1);
            let ok = anchors[1..].iter().all(|&(id, tx, ty)| {
                let q = m.apply(coords[&id]);
                (q.0 + t.0, q.1 + t.1) == (tx, ty)
            });
            ok.then_some((m, t))
        })
        .collect();
    assert_eq!(fits.len(), 1, "expected exactly one fitting orientation");
    let (m, t) = fits[0];

    let q = m.apply(coords[&query]);
    format!("{},{}", q.0 + t.0, q.1 + t.1)
}

fn main() {
    let input = aoc::read_input("inputs/day-06a.txt");
    println!("Part 1: {}", middle_light(&input));
    println!("Part 2: {}", part2(&input, [(1, 47, 30), (2, 29, 59), (3, 56, 35)], 2026));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn example_middle() {
        assert_eq!(middle_light(EXAMPLE), 6);
    }

    #[test]
    fn example_oriented() {
        // Placing lights 1, 2, 3 at (11,20), (10,22), (12,20) puts
        // light 7 at (12,22).
        assert_eq!(
            part2(EXAMPLE, [(1, 11, 20), (2, 10, 22), (3, 12, 20)], 7),
            "12,22"
        );
    }
}
