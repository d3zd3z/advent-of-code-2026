//! Day 6: Obscured Airfield.
//!
//! Part 1: the lights form a square grid where each light is wired to its
//! orthogonal neighbours. Find the ID of the light in the exact middle.
//!
//! Approach: in an N x N grid, the boundary nodes are exactly those with fewer
//! than four neighbours. Removing them leaves an (N-2) x (N-2) grid whose
//! boundary is again the nodes with fewer than four neighbours *within the
//! remaining set*. Peeling layers this way until one node remains yields the
//! centre of an odd-sized grid.
//!
//! Part 2: rebuild every light's grid position by growing an embedding from a
//! corner, then find the one of the eight flips/rotations that puts lights 1,
//! 2 and 3 at their specified coordinates, and read off light 2026.

use std::collections::{HashMap, HashSet};

use aoc::read_input;

type Pos = (i64, i64);
type Adj = HashMap<u64, HashSet<u64>>;

const DIRS: [Pos; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// Parse the manual into an undirected adjacency map.
fn parse(input: &str) -> Adj {
    let mut adj: Adj = HashMap::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (id, rest) = line
            .split_once('-')
            .unwrap_or_else(|| panic!("missing '-' in {line:?}"));
        let id: u64 = id.trim().parse().unwrap_or_else(|e| panic!("bad id {id:?}: {e}"));
        adj.entry(id).or_default();
        for other in rest.split(',') {
            let other: u64 = other
                .trim()
                .parse()
                .unwrap_or_else(|e| panic!("bad id {other:?}: {e}"));
            adj.entry(id).or_default().insert(other);
            adj.entry(other).or_default().insert(id);
        }
    }
    adj
}

/// The ID of the light at the centre of the grid.
fn centre(adj: &Adj) -> u64 {
    let mut remaining: HashSet<u64> = adj.keys().copied().collect();
    loop {
        if remaining.len() == 1 {
            return *remaining.iter().next().unwrap();
        }
        let boundary: Vec<u64> = remaining
            .iter()
            .copied()
            .filter(|v| adj[v].iter().filter(|w| remaining.contains(w)).count() < 4)
            .collect();
        assert!(
            !boundary.is_empty() && boundary.len() < remaining.len(),
            "not a grid: {} lights remain with no peelable boundary",
            remaining.len()
        );
        for v in boundary {
            remaining.remove(&v);
        }
    }
}

/// Would light `m` at cell `q` agree with every placed light around `q`?
fn consistent(m: u64, q: Pos, adj: &Adj, pos: &HashMap<u64, Pos>, occ: &HashMap<Pos, u64>) -> bool {
    let mut around = 0;
    for (dx, dy) in DIRS {
        if let Some(&k) = occ.get(&(q.0 + dx, q.1 + dy)) {
            around += 1;
            if !adj[&m].contains(&k) {
                return false;
            }
        }
    }
    around == adj[&m].iter().filter(|n| pos.contains_key(n)).count()
}

/// Grid position of every light, up to one of the eight symmetries of the
/// square. Seeds a 2x2 block at a corner, then repeatedly extends each placed
/// 2x2 block across one of its sides: the two lights beyond that side are the
/// only unplaced neighbours of the side's lights that are adjacent to each
/// other, so the extension is forced.
fn embed(adj: &Adj) -> HashMap<u64, Pos> {
    let mut pos: HashMap<u64, Pos> = HashMap::new();
    let mut occ: HashMap<Pos, u64> = HashMap::new();
    let mut place = |n: u64, p: Pos, pos: &mut HashMap<u64, Pos>, occ: &mut HashMap<Pos, u64>| {
        pos.insert(n, p);
        occ.insert(p, n);
    };

    let corner = *adj
        .iter()
        .filter(|(_, ns)| ns.len() == 2)
        .map(|(id, _)| id)
        .min()
        .expect("no corner light");
    let mut ns: Vec<u64> = adj[&corner].iter().copied().collect();
    ns.sort_unstable();
    let (a, b) = (ns[0], ns[1]);
    let d = *adj[&a]
        .intersection(&adj[&b])
        .find(|&&x| x != corner)
        .expect("corner has no square");
    place(corner, (0, 0), &mut pos, &mut occ);
    place(a, (1, 0), &mut pos, &mut occ);
    place(b, (0, 1), &mut pos, &mut occ);
    place(d, (1, 1), &mut pos, &mut occ);

    loop {
        let mut progress = false;
        let mut origins: Vec<Pos> = occ.keys().copied().collect();
        origins.sort_unstable();
        for p in origins {
            // The 2x2 block with corner `p`; each side with its outward step.
            let sides = [
                (p, (p.0 + 1, p.1), (0, -1)),
                ((p.0, p.1 + 1), (p.0 + 1, p.1 + 1), (0, 1)),
                (p, (p.0, p.1 + 1), (-1, 0)),
                ((p.0 + 1, p.1), (p.0 + 1, p.1 + 1), (1, 0)),
            ];
            for (s1, s2, w) in sides {
                let (Some(&n1), Some(&n2)) = (occ.get(&s1), occ.get(&s2)) else {
                    continue;
                };
                let q1 = (s1.0 + w.0, s1.1 + w.1);
                let q2 = (s2.0 + w.0, s2.1 + w.1);
                if occ.contains_key(&q1) || occ.contains_key(&q2) {
                    continue;
                }
                let unplaced = |n: u64| {
                    let mut v: Vec<u64> = adj[&n].iter().copied().filter(|x| !pos.contains_key(x)).collect();
                    v.sort_unstable();
                    v
                };
                let xs = unplaced(n1);
                let ys = unplaced(n2);
                let pairs: Vec<(u64, u64)> = xs
                    .iter()
                    .flat_map(|&x| ys.iter().map(move |&y| (x, y)))
                    .filter(|&(x, y)| adj[&x].contains(&y))
                    .collect();
                if let [(x, y)] = pairs[..] {
                    place(x, q1, &mut pos, &mut occ);
                    place(y, q2, &mut pos, &mut occ);
                    progress = true;
                }
            }
        }
        if pos.len() == adj.len() {
            break;
        }
        // Fallback for lights that no square extension reaches: accept a
        // single unplaced light only if exactly one free grid cell beside a
        // placed neighbour is consistent with all its placed neighbours.
        if !progress {
            let mut todo: Vec<u64> = adj.keys().copied().filter(|m| !pos.contains_key(m)).collect();
            todo.sort_unstable();
            for m in todo {
                let mut cands: HashSet<Pos> = HashSet::new();
                for n in adj[&m].iter().filter(|n| pos.contains_key(n)) {
                    let p = pos[n];
                    for (dx, dy) in DIRS {
                        let q = (p.0 + dx, p.1 + dy);
                        if !occ.contains_key(&q) && consistent(m, q, adj, &pos, &occ) {
                            cands.insert(q);
                        }
                    }
                }
                if let [q] = cands.iter().copied().collect::<Vec<_>>()[..] {
                    place(m, q, &mut pos, &mut occ);
                    progress = true;
                    break;
                }
            }
        }
        if !progress {
            break;
        }
    }

    assert_eq!(pos.len(), adj.len(), "embedding stalled after {} lights", pos.len());
    // Final check: the placed lights form exactly the induced unit-step grid.
    let unit_pairs = occ
        .keys()
        .map(|&(x, y)| DIRS.iter().filter(|(dx, dy)| occ.contains_key(&(x + dx, y + dy))).count())
        .sum::<usize>()
        / 2;
    let edges: usize = adj.values().map(HashSet::len).sum::<usize>() / 2;
    assert_eq!(unit_pairs, edges, "embedding is not a faithful grid");
    pos
}

/// The eight flips/rotations of the grid, as 2x2 integer matrices.
fn symmetries() -> Vec<[[i64; 2]; 2]> {
    let mut out = Vec::new();
    for swap in [false, true] {
        for sx in [1, -1] {
            for sy in [1, -1] {
                out.push(if swap { [[0, sx], [sy, 0]] } else { [[sx, 0], [0, sy]] });
            }
        }
    }
    out
}

fn apply(m: &[[i64; 2]; 2], v: Pos) -> Pos {
    (m[0][0] * v.0 + m[0][1] * v.1, m[1][0] * v.0 + m[1][1] * v.1)
}

/// Coordinates of `query` once the grid is oriented so that lights `a`, `b`,
/// `c` sit at `ca`, `cb`, `cc`.
fn locate(input: &str, (a, ca): (u64, Pos), (b, cb): (u64, Pos), (c, cc): (u64, Pos), query: u64) -> Pos {
    let adj = parse(input);
    let pos = embed(&adj);
    let p = |id: u64| *pos.get(&id).unwrap_or_else(|| panic!("no light {id}"));
    let (pa, pb, pc) = (p(a), p(b), p(c));
    let want_b = (cb.0 - ca.0, cb.1 - ca.1);
    let want_c = (cc.0 - ca.0, cc.1 - ca.1);
    let matches: Vec<[[i64; 2]; 2]> = symmetries()
        .into_iter()
        .filter(|m| {
            let db = apply(m, (pb.0 - pa.0, pb.1 - pa.1));
            let dc = apply(m, (pc.0 - pa.0, pc.1 - pa.1));
            db == want_b && dc == want_c
        })
        .collect();
    assert_eq!(matches.len(), 1, "expected exactly one orientation, got {}", matches.len());
    let m = matches[0];
    let pq = p(query);
    let d = apply(&m, (pq.0 - pa.0, pq.1 - pa.1));
    (ca.0 + d.0, ca.1 + d.1)
}

fn part1(input: &str) -> u64 {
    centre(&parse(input))
}

fn part2(input: &str) -> (i64, i64) {
    locate(input, (1, (47, 30)), (2, (29, 59)), (3, (56, 35)), 2026)
}

fn main() {
    let input = read_input("inputs/day-06a.txt");
    println!("lights: {}", parse(&input).len());
    println!("part 1: {}", part1(&input));
    let (x, y) = part2(&input);
    println!("part 2: {x},{y}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";

    #[test]
    fn example() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn example_part2() {
        let at = locate(EXAMPLE, (1, (11, 20)), (2, (10, 22)), (3, (12, 20)), 7);
        assert_eq!(at, (12, 22));
    }
}
