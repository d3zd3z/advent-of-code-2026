use std::collections::HashMap;

enum Rule {
    At(i64, i64),
    From(String, i64, i64),
    Between(String, String),
}

fn parse(input: &str) -> Vec<(String, Rule)> {
    let mut m = Vec::new();
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let w: Vec<&str> = line.split_whitespace().collect();
        let name = w[0].to_string();
        let pair = |s: &str| -> (i64, i64) {
            let (a, b) = s.split_once(',').unwrap();
            (a.parse().unwrap(), b.parse().unwrap())
        };
        let rule = if w[2] == "at" {
            let (x, y) = pair(w[3]);
            Rule::At(x, y)
        } else if w[2] == "between" {
            Rule::Between(w[3].to_string(), w[5].to_string())
        } else {
            let (x, y) = pair(w[2]);
            Rule::From(w[4].to_string(), x, y)
        };
        m.push((name, rule));
    }
    m
}

// Relations are bidirectional, so propagate constraints in every direction.
fn solve(input: &str, target: &str) -> (f64, f64) {
    let rules = parse(input);
    let mut known: HashMap<String, (f64, f64)> = HashMap::new();
    loop {
        let mut new: Vec<(String, (f64, f64))> = Vec::new();
        for (n, r) in rules.iter() {
            match r {
                Rule::At(x, y) => new.push((n.clone(), (*x as f64, *y as f64))),
                Rule::From(o, dx, dy) => {
                    let (dx, dy) = (*dx as f64, *dy as f64);
                    if let Some(&(x, y)) = known.get(o) {
                        new.push((n.clone(), (x + dx, y + dy)));
                    }
                    if let Some(&(x, y)) = known.get(n) {
                        new.push((o.clone(), (x - dx, y - dy)));
                    }
                }
                Rule::Between(a, b) => {
                    let (ka, kb, kn) = (known.get(a), known.get(b), known.get(n));
                    if let (Some(&(ax, ay)), Some(&(bx, by))) = (ka, kb) {
                        new.push((n.clone(), ((ax + bx) / 2.0, (ay + by) / 2.0)));
                    }
                    if let (Some(&(ax, ay)), Some(&(zx, zy))) = (ka, kn) {
                        new.push((b.clone(), (2.0 * zx - ax, 2.0 * zy - ay)));
                    }
                    if let (Some(&(bx, by)), Some(&(zx, zy))) = (kb, kn) {
                        new.push((a.clone(), (2.0 * zx - bx, 2.0 * zy - by)));
                    }
                }
            }
        }
        let mut changed = false;
        for (k, v) in new {
            if !known.contains_key(&k) {
                known.insert(k, v);
                changed = true;
            }
        }
        if known.contains_key(target) || !changed {
            break;
        }
    }
    known[target]
}


// Solve as a linear system (handles cycles where propagation stalls).
fn solve_linear(input: &str, target: &str) -> (f64, f64) {
    let rules = parse(input);
    let mut idx: HashMap<&str, usize> = HashMap::new();
    for (n, r) in &rules {
        let l = idx.len();
        idx.entry(n.as_str()).or_insert(l);
        match r {
            Rule::From(o, ..) => {
                let l = idx.len();
                idx.entry(o.as_str()).or_insert(l);
            }
            Rule::Between(a, b) => {
                for k in [a, b] {
                    let l = idx.len();
                    idx.entry(k.as_str()).or_insert(l);
                }
            }
            _ => {}
        }
    }
    let nv = idx.len();
    // row: nv coefficients, then rhs x, rhs y
    let mut rows: Vec<Vec<f64>> = Vec::new();
    for (n, r) in &rules {
        let mut row = vec![0.0; nv + 2];
        let i = idx[n.as_str()];
        match r {
            Rule::At(x, y) => {
                row[i] = 1.0;
                row[nv] = *x as f64;
                row[nv + 1] = *y as f64;
            }
            Rule::From(o, dx, dy) => {
                row[i] += 1.0;
                row[idx[o.as_str()]] -= 1.0;
                row[nv] = *dx as f64;
                row[nv + 1] = *dy as f64;
            }
            Rule::Between(a, b) => {
                row[i] += 2.0;
                row[idx[a.as_str()]] -= 1.0;
                row[idx[b.as_str()]] -= 1.0;
            }
        }
        rows.push(row);
    }
    let mut r = 0;
    let mut pivcol = vec![usize::MAX; nv];
    for c in 0..nv {
        let Some(p) = (r..rows.len())
            .max_by(|&a, &b| rows[a][c].abs().partial_cmp(&rows[b][c].abs()).unwrap())
        else {
            break;
        };
        if rows[p][c].abs() < 1e-9 {
            continue;
        }
        rows.swap(r, p);
        let pv = rows[r][c];
        for v in rows[r].iter_mut() {
            *v /= pv;
        }
        let pr = rows[r].clone();
        for (k, row) in rows.iter_mut().enumerate() {
            if k != r && row[c].abs() > 1e-12 {
                let f = row[c];
                for (a, b) in row.iter_mut().zip(&pr) {
                    *a -= f * b;
                }
            }
        }
        pivcol[c] = r;
        r += 1;
    }
    for row in &rows[r..] {
        assert!(row[nv].abs() < 1e-6 && row[nv + 1].abs() < 1e-6, "inconsistent");
    }
    let t = idx[target];
    let pr = pivcol[t];
    assert!(pr != usize::MAX, "undetermined");
    for c in 0..nv {
        if c != t {
            assert!(rows[pr][c].abs() < 1e-9, "depends on free var");
        }
    }
    (rows[pr][nv], rows[pr][nv + 1])
}

fn main() {
    let path = std::env::args().nth(1).expect("input path");
    let input = std::fs::read_to_string(path).unwrap();
    let (x, y) = solve(&input, "SHOVEL");
    println!("Part 1: {},{}", x, y);
    let (x, y) = solve_linear(&input, "X");
    println!("Part 2: {},{}", x, y);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        let ex = "A is at 10606,13707\nB is +17,-161 from A\nC is -91,+60 from D\nE is at 10379,13888\nG is +0,-0 from H\nSHOVEL is between F and C\nF is at 9960,13817\nD is between E and B\n";
        assert_eq!(solve(ex, "SHOVEL"), (10185.0, 13797.0));
    }
}
