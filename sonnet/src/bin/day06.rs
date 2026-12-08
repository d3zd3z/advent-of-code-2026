use std::collections::{HashMap, VecDeque};

type Adj = HashMap<u32, Vec<u32>>;

fn parse(input: &str) -> Adj {
    let mut adj: HashMap<u32, Vec<u32>> = HashMap::new();
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let (a, rest) = line.trim().split_once('-').unwrap();
        let a: u32 = a.parse().unwrap();
        adj.entry(a).or_default();
        for b in rest.split(',') {
            let b: u32 = b.parse().unwrap();
            adj.entry(a).or_default().push(b);
            adj.entry(b).or_default().push(a);
        }
    }
    for v in adj.values_mut() {
        v.sort();
        v.dedup();
    }
    adj
}

fn bfs(adj: &Adj, s: u32) -> HashMap<u32, i64> {
    let mut dist = HashMap::new();
    dist.insert(s, 0i64);
    let mut q = VecDeque::from([s]);
    while let Some(u) = q.pop_front() {
        let d = dist[&u];
        for &w in &adj[&u] {
            if !dist.contains_key(&w) {
                dist.insert(w, d + 1);
                q.push_back(w);
            }
        }
    }
    dist
}

fn locate(input: &str, fixed: [(u32, (i64, i64)); 3], target: u32) -> (i64, i64) {
    let adj = parse(input);
    let n = (adj.len() as f64).sqrt().round() as i64;
    assert_eq!(n * n, adj.len() as i64);
    let mut corners: Vec<u32> = adj.iter().filter(|(_, v)| v.len() == 2).map(|(k, _)| *k).collect();
    corners.sort();
    let c0 = corners[0];
    let d0 = bfs(&adj, c0);
    let a = *corners.iter().find(|&&c| d0[&c] == n - 1).unwrap();
    let da = bfs(&adj, a);
    let local = |id: u32| -> (i64, i64) {
        let x = (d0[&id] - da[&id] + n - 1) / 2;
        let y = (d0[&id] + da[&id] - (n - 1)) / 2;
        (x, y)
    };
    for t in 0..8 {
        let tr = |id: u32| -> (i64, i64) {
            let (mut x, mut y) = local(id);
            if t & 1 != 0 { x = n - 1 - x; }
            if t & 2 != 0 { y = n - 1 - y; }
            if t & 4 != 0 { std::mem::swap(&mut x, &mut y); }
            (x, y)
        };
        let (l1, w1) = (tr(fixed[0].0), fixed[0].1);
        let (dx, dy) = (w1.0 - l1.0, w1.1 - l1.1);
        if fixed.iter().all(|&(id, w)| { let l = tr(id); (l.0 + dx, l.1 + dy) == w }) {
            let l = tr(target);
            return (l.0 + dx, l.1 + dy);
        }
    }
    panic!("no orientation");
}

fn center(input: &str) -> u32 {
    let adj = parse(input);
    // Center of a square grid = node of minimum eccentricity.
    let mut best: Vec<(u32, u32)> = Vec::new();
    for &s in adj.keys() {
        let mut dist: HashMap<u32, u32> = HashMap::new();
        dist.insert(s, 0);
        let mut q = VecDeque::from([s]);
        let mut ecc = 0;
        while let Some(u) = q.pop_front() {
            let d = dist[&u];
            ecc = d;
            for &w in &adj[&u] {
                if !dist.contains_key(&w) {
                    dist.insert(w, d + 1);
                    q.push_back(w);
                }
            }
        }
        best.push((ecc, s));
    }
    best.sort();
    assert!(best.len() < 2 || best[0].0 < best[1].0, "center not unique");
    best[0].1
}

fn main() {
    let path = std::env::args().nth(1).expect("input path");
    let input = std::fs::read_to_string(path).unwrap();
    println!("Part 1: {}", center(&input));
    let r = locate(&input, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026);
    println!("Part 2: {},{}", r.0, r.1);
}

#[cfg(test)]
mod tests {
    #[test]
    fn example() {
        let s = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";
        assert_eq!(super::center(s), 6);
        assert_eq!(super::locate(s, [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))], 7), (12, 22));
    }
}
