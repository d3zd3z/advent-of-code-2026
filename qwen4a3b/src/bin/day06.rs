//! Day 6: Obscured Airfield.
//! Part 1: the instruction manual lists, for each light, the IDs of the
//!         orthogonally adjacent lights it is wired to. The lights form a
//!         square grid; reconstruct the grid and report the ID of the light
//!         exactly in the middle.
//! Part 2: the grid's orientation is fixed by pinning lights 1, 2 and 3 to
//!         known coordinates; report the coordinates of light 2026.

use std::collections::{HashMap, HashSet, VecDeque};

use aoc::read_input;

/// The lights, keyed by ID, with their wire connections. Each connection is
/// stored once, from whichever endpoint's manual page mentions it.
type Adj = HashMap<u32, Vec<u32>>;

/// A reconstructed square grid: each light's (row, col). The orientation is
/// arbitrary (any corner may be (0,0)); part 2 fixes it.
struct Grid {
    pos: HashMap<u32, (isize, isize)>,
    side: usize,
}

fn parse_manual(input: &str) -> Adj {
    let mut adj: Adj = HashMap::new();
    let mut seen: HashSet<(u32, u32)> = HashSet::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (id_s, rest) = line.split_once('-').expect("manual line with a dash");
        let id: u32 = id_s.parse().expect("light ID");
        adj.entry(id).or_default();
        for other_s in rest.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let other: u32 = other_s.parse().expect("neighbor ID");
            if seen.insert((id.min(other), id.max(other))) {
                adj.entry(id).or_default().push(other);
                adj.entry(other).or_default().push(id);
            }
        }
    }
    adj
}

/// Breadth-first search over the wire graph; returns each reachable light's
/// graph distance from `start`.
fn bfs(adj: &Adj, start: u32) -> HashMap<u32, usize> {
    let mut dist = HashMap::new();
    dist.insert(start, 0usize);
    let mut queue = VecDeque::from([start]);
    while let Some(u) = queue.pop_front() {
        let d = dist[&u] + 1;
        for &v in &adj[&u] {
            if !dist.contains_key(&v) {
                dist.insert(v, d);
                queue.push_back(v);
            }
        }
    }
    dist
}

/// Reconstruct the square grid from the instruction manual, validating that
/// every wire connects orthogonally adjacent cells.
fn reconstruct(input: &str) -> Grid {
    let adj = parse_manual(input);
    let n = adj.len();
    let side = (n as f64).sqrt() as usize;
    assert!(side * side == n, "lights do not form a square grid");
    if side == 1 {
        let id = *adj.keys().next().unwrap();
        let mut pos = HashMap::new();
        pos.insert(id, (0, 0));
        return Grid { pos, side };
    }
    assert!(side % 2 == 1, "even-sided grid has no exact middle light");

    // Corner lights are the only ones with exactly two wires.
    let corners: Vec<u32> = adj
        .iter()
        .filter(|(_, wires)| wires.len() == 2)
        .map(|(&id, _)| id)
        .collect();
    assert_eq!(corners.len(), 4, "expected four corner lights");

    // BFS from one corner `p` and from the two corners adjacent to it, so
    // that p can be treated as (0,0), one adjacent corner as (0, side-1) and
    // the other as (side-1, 0). In a full grid the distances then satisfy
    //   dp = r + c,  dx = r + (side-1-c),  dy = (side-1-r) + c,
    // which pins down every light's coordinates (the two adjacent corners
    // may be swapped; that only mirrors the grid and leaves every light's
    // relative placement unchanged).
    let p = corners[0];
    let dist_p = bfs(&adj, p);
    assert_eq!(dist_p.len(), n, "wire graph is not connected");
    let mut others: Vec<u32> = corners[1..].to_vec();
    let q_pos = others
        .iter()
        .position(|&c| dist_p[&c] == 2 * (side - 1))
        .expect("corner opposite p");
    others.remove(q_pos);
    let (x, y) = (others[0], others[1]);
    let dist_x = bfs(&adj, x);
    let dist_y = bfs(&adj, y);

    let mut pos: HashMap<u32, (isize, isize)> = HashMap::with_capacity(n);
    let mut occupied = vec![false; side * side];
    for &id in adj.keys() {
        let dp = dist_p[&id] as isize;
        let dx = dist_x[&id] as isize;
        let dy = dist_y[&id] as isize;
        let c = (side as isize - 1 - (dx - dp)) / 2;
        let r = (side as isize - 1 - (dy - dp)) / 2;
        assert!(
            (0..side as isize).contains(&r) && (0..side as isize).contains(&c),
            "light {id} landed outside the grid"
        );
        let idx = (r * side as isize + c) as usize;
        assert!(!occupied[idx], "two lights share a grid cell");
        occupied[idx] = true;
        pos.insert(id, (r, c));
    }

    // Validate the reconstruction: every wire must connect orthogonally
    // adjacent cells.
    for (&id, wires) in &adj {
        let &(r1, c1) = &pos[&id];
        for &other in wires {
            let &(r2, c2) = &pos[&other];
            assert_eq!(
                (r1 - r2).abs() + (c1 - c2).abs(),
                1,
                "wires {id}-{other} are not adjacent"
            );
        }
    }

    Grid { pos, side }
}

/// The ID of the light exactly in the middle of the grid (part 1).
fn part1(input: &str) -> u32 {
    let grid = reconstruct(input);
    let m = (grid.side - 1) / 2;
    for (&id, &(r, c)) in &grid.pos {
        if r == m as isize && c == m as isize {
            return id;
        }
    }
    panic!("a middle light always exists for odd sides")
}

/// An anchor light and the coordinates it must be placed at.
type Anchor = (u32, (isize, isize));

/// Place the grid so that each anchor light lands at its coordinates, then
/// return the placed coordinates of the light with ID `query`.
///
/// Three non-collinear points determine a unique isometry, so the placement
/// is forced: its linear part A must satisfy `A u = up` and `A v = vp` for
/// the anchor difference vectors u, v, which gives for any offset w
/// `A w = (cross(w, v) * up + cross(u, w) * vp) / cross(u, v)`.
fn place(grid: &Grid, anchors: [Anchor; 3], query: u32) -> (isize, isize) {
    let a = [
        grid.pos[&anchors[0].0],
        grid.pos[&anchors[1].0],
        grid.pos[&anchors[2].0],
    ];
    let t = [anchors[0].1, anchors[1].1, anchors[2].1];
    let u = (a[1].0 - a[0].0, a[1].1 - a[0].1);
    let v = (a[2].0 - a[0].0, a[2].1 - a[0].1);
    let up = (t[1].0 - t[0].0, t[1].1 - t[0].1);
    let vp = (t[2].0 - t[0].0, t[2].1 - t[0].1);
    // An isometry exists only if the anchor triangle is congruent to its
    // image; check all three squared side lengths.
    let d2 = |p: (isize, isize)| p.0 * p.0 + p.1 * p.1;
    assert_eq!(d2(u), d2(up), "anchor lights 1-2 mismatch");
    assert_eq!(d2(v), d2(vp), "anchor lights 1-3 mismatch");
    let w = (a[2].0 - a[1].0, a[2].1 - a[1].1);
    let wp = (t[2].0 - t[1].0, t[2].1 - t[1].1);
    assert_eq!(d2(w), d2(wp), "anchor lights 2-3 mismatch");
    let d = u.0 * v.1 - v.0 * u.1;
    assert_ne!(d, 0, "anchor lights are collinear");
    // Offset of the query light from anchor 1, mapped through A and shifted
    // to anchor 1's target coordinates.
    let q = (grid.pos[&query].0 - a[0].0, grid.pos[&query].1 - a[0].1);
    let cross_qv = q.0 * v.1 - q.1 * v.0;
    let cross_uq = u.0 * q.1 - u.1 * q.0;
    let nx = cross_qv * up.0 + cross_uq * vp.0;
    let ny = cross_qv * up.1 + cross_uq * vp.1;
    assert_eq!(nx % d, 0, "non-integer placement");
    assert_eq!(ny % d, 0, "non-integer placement");
    (t[0].0 + nx / d, t[0].1 + ny / d)
}

#[test]
fn part1_example() {
    let example = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
    assert_eq!(part1(example), 6);
}

#[test]
fn part2_example() {
    let example = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
    let grid = reconstruct(example);
    let anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
    assert_eq!(place(&grid, anchors, 7), (12, 22));
}

fn main() {
    let input = read_input("inputs/day-06a.txt");
    println!("Part 1: {}", part1(&input));
    let grid = reconstruct(&input);
    let anchors = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    let (x, y) = place(&grid, anchors, 2026);
    println!("Part 2: {x},{y}");
}