use std::collections::{HashMap, VecDeque};

/// Parse the manual into an undirected adjacency list; returns (ids, adj).
fn parse(input: &str) -> (Vec<u64>, Vec<Vec<usize>>) {
    let mut index: HashMap<u64, usize> = HashMap::new();
    let mut ids = Vec::new();
    let mut adj: Vec<Vec<usize>> = Vec::new();
    let mut get = |id: u64, ids: &mut Vec<u64>, adj: &mut Vec<Vec<usize>>| {
        *index.entry(id).or_insert_with(|| {
            ids.push(id);
            adj.push(Vec::new());
            ids.len() - 1
        })
    };
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (a, rest) = line.split_once('-').expect("dash");
        let a = get(a.parse().unwrap(), &mut ids, &mut adj);
        for b in rest.split(',') {
            let b = get(b.trim().parse().unwrap(), &mut ids, &mut adj);
            if !adj[a].contains(&b) {
                adj[a].push(b);
                adj[b].push(a);
            }
        }
    }
    (ids, adj)
}

fn bfs(adj: &[Vec<usize>], start: usize) -> Vec<u32> {
    let mut dist = vec![u32::MAX; adj.len()];
    dist[start] = 0;
    let mut q = VecDeque::from([start]);
    while let Some(u) = q.pop_front() {
        for &v in &adj[u] {
            if dist[v] == u32::MAX {
                dist[v] = dist[u] + 1;
                q.push_back(v);
            }
        }
    }
    dist
}

/// The middle of an odd-sided grid is the unique light of minimum eccentricity.
fn part1(input: &str) -> u64 {
    let (ids, adj) = parse(input);
    let n = ids.len();
    let side = (n as f64).sqrt().round() as usize;
    assert_eq!(side * side, n, "not a square grid: {n} lights");
    assert!(side % 2 == 1, "even side {side}: no middle");
    let ecc: Vec<u32> = (0..n)
        .map(|s| *bfs(&adj, s).iter().max().unwrap())
        .collect();
    let min = *ecc.iter().min().unwrap();
    assert_eq!(min as usize, side - 1, "unexpected radius");
    let centers: Vec<usize> = (0..n).filter(|&i| ecc[i] == min).collect();
    assert_eq!(centers.len(), 1, "middle is not unique");
    // Sanity: degree profile of a grid.
    let corners = adj.iter().filter(|a| a.len() == 2).count();
    assert!(side == 1 || corners == 4, "expected 4 corners, got {corners}");
    ids[centers[0]]
}

/// Lay the lights out on a side x side grid; returns local (i, j) per node index.
fn embed(adj: &[Vec<usize>]) -> Vec<(i64, i64)> {
    let n = adj.len();
    let side = (n as f64).sqrt().round() as usize;
    assert_eq!(side * side, n, "not a square grid: {n} lights");
    let s1 = side as i64 - 1;
    let c0 = (0..n).find(|&i| adj[i].len() == 2).expect("corner");
    let d0 = bfs(adj, c0);
    // An adjacent corner is a degree-2 light at distance side-1.
    let a = (0..n)
        .find(|&i| adj[i].len() == 2 && d0[i] as i64 == s1)
        .expect("adjacent corner");
    let da = bfs(adj, a);
    let pos: Vec<(i64, i64)> = (0..n)
        .map(|v| {
            let (x, y) = (d0[v] as i64, da[v] as i64);
            assert!((x - y + s1) % 2 == 0);
            ((x - y + s1) / 2, (x + y - s1) / 2)
        })
        .collect();
    // Verify: a bijection onto the grid, and edges are exactly the unit steps.
    let mut seen = vec![false; n];
    for &(i, j) in &pos {
        assert!(i >= 0 && i <= s1 && j >= 0 && j <= s1, "off grid");
        let k = (i * side as i64 + j) as usize;
        assert!(!seen[k], "two lights at the same spot");
        seen[k] = true;
    }
    let mut edges = 0;
    for u in 0..n {
        for &v in &adj[u] {
            let d = (pos[u].0 - pos[v].0).abs() + (pos[u].1 - pos[v].1).abs();
            assert_eq!(d, 1, "wire is not a unit step");
            edges += 1;
        }
    }
    assert_eq!(edges, 4 * side * (side - 1), "missing wires");
    pos
}

/// Orient the grid so the anchors (id, x, y) line up; return coordinates of `target`.
fn part2(input: &str, anchors: &[(u64, i64, i64)], target: u64) -> (i64, i64) {
    let (ids, adj) = parse(input);
    let pos = embed(&adj);
    let at = |id: u64| pos[ids.iter().position(|&x| x == id).unwrap_or_else(|| panic!("no light {id}"))];
    let mut results = Vec::new();
    for t in 0..8 {
        let tf = |(i, j): (i64, i64)| {
            let (i, j) = if t & 4 != 0 { (j, i) } else { (i, j) };
            (if t & 1 != 0 { -i } else { i }, if t & 2 != 0 { -j } else { j })
        };
        let p = tf(at(anchors[0].0));
        let (ox, oy) = (anchors[0].1 - p.0, anchors[0].2 - p.1);
        let place = |id: u64| {
            let q = tf(at(id));
            (q.0 + ox, q.1 + oy)
        };
        if anchors.iter().all(|&(id, x, y)| place(id) == (x, y)) {
            results.push(place(target));
        }
    }
    results.dedup();
    assert_eq!(results.len(), 1, "orientation not unique: {results:?}");
    results[0]
}

fn main() {
    let path = std::env::args().nth(1).expect("usage: day06 <input>");
    let input = std::fs::read_to_string(path).expect("read input");
    println!("Part 1: {}", part1(&input));
    let (x, y) = part2(&input, &[(1, 47, 30), (2, 29, 59), (3, 56, 35)], 2026);
    println!("Part 2: {x},{y}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn example_part2() {
        let a = [(1, 11, 20), (2, 10, 22), (3, 12, 20)];
        assert_eq!(part2(EXAMPLE, &a, 7), (12, 22));
    }
}
