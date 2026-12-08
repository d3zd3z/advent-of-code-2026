use std::collections::HashMap;

enum Rule {
    At(i64, i64),
    Off(i64, i64, String),
    Mid(String, String),
}

fn parse(input: &str) -> Vec<(String, Rule)> {
    let mut m = Vec::new();
    for line in input.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.is_empty() {
            continue;
        }
        let pair = |s: &str| -> (i64, i64) {
            let (a, b) = s.split_once(',').unwrap();
            (a.parse().unwrap(), b.parse().unwrap())
        };
        let rule = match w[2] {
            "at" => {
                let (x, y) = pair(w[3]);
                Rule::At(x, y)
            }
            "between" => Rule::Mid(w[3].to_string(), w[5].to_string()),
            _ => {
                let (x, y) = pair(w[2]);
                Rule::Off(x, y, w[4].to_string())
            }
        };
        m.push((w[0].to_string(), rule));
    }
    m
}

/// A location may have several instructions; apply whichever become
/// resolvable until nothing changes. With `bidir`, instructions are also
/// used backwards (any one unknown in a relation can be derived).
fn solve(rules: &[(String, Rule)], bidir: bool) -> HashMap<String, (f64, f64)> {
    let mut known: HashMap<String, (f64, f64)> = HashMap::new();
    loop {
        let mut changed = false;
        for (name, rule) in rules {
            let mut found: Vec<(&String, (f64, f64))> = Vec::new();
            let me = known.get(name).copied();
            match rule {
                Rule::At(x, y) => found.push((name, (*x as f64, *y as f64))),
                Rule::Off(dx, dy, b) => {
                    let (dx, dy) = (*dx as f64, *dy as f64);
                    if let Some(&(x, y)) = known.get(b) {
                        found.push((name, (x + dx, y + dy)));
                    } else if let (true, Some((x, y))) = (bidir, me) {
                        found.push((b, (x - dx, y - dy)));
                    }
                }
                Rule::Mid(a, b) => match (known.get(a).copied(), known.get(b).copied()) {
                    (Some((ax, ay)), Some((bx, by))) => {
                        found.push((name, ((ax + bx) / 2.0, (ay + by) / 2.0)));
                    }
                    (Some((ax, ay)), None) if bidir => {
                        if let Some((x, y)) = me {
                            found.push((b, (2.0 * x - ax, 2.0 * y - ay)));
                        }
                    }
                    (None, Some((bx, by))) if bidir => {
                        if let Some((x, y)) = me {
                            found.push((a, (2.0 * x - bx, 2.0 * y - by)));
                        }
                    }
                    _ => {}
                },
            }
            for (n, p) in found {
                match known.get(n) {
                    Some(&q) => {
                        if p != q {
                            eprintln!("inconsistent {n}: {p:?} vs {q:?}");
                        }
                    }
                    None => {
                        known.insert(n.clone(), p);
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            return known;
        }
    }
}

fn part1(input: &str) -> String {
    let rules = parse(input);
    let known = solve(&rules, false);
    let (x, y) = known["SHOVEL"];
    format!("{x},{y}")
}

/// Part 2: treat every instruction as a linear equation and solve the whole
/// system by Gauss-Jordan elimination (x and y share the coefficient matrix).
fn part2(input: &str) -> Option<String> {
    let rules = parse(input);
    let mut idx: HashMap<String, usize> = HashMap::new();
    let id = |s: &str, idx: &mut HashMap<String, usize>| -> usize {
        let n = idx.len();
        *idx.entry(s.to_string()).or_insert(n)
    };
    let mut eqs: Vec<(Vec<(usize, f64)>, f64, f64)> = Vec::new();
    for (name, rule) in &rules {
        let n = id(name, &mut idx);
        match rule {
            Rule::At(x, y) => eqs.push((vec![(n, 1.0)], *x as f64, *y as f64)),
            Rule::Off(dx, dy, b) => {
                let b = id(b, &mut idx);
                eqs.push((vec![(n, 1.0), (b, -1.0)], *dx as f64, *dy as f64));
            }
            Rule::Mid(a, b) => {
                let a = id(a, &mut idx);
                let b = id(b, &mut idx);
                eqs.push((vec![(n, 2.0), (a, -1.0), (b, -1.0)], 0.0, 0.0));
            }
        }
    }
    let nv = idx.len();
    let mut m: Vec<Vec<f64>> = eqs
        .iter()
        .map(|(terms, x, y)| {
            let mut row = vec![0.0; nv + 2];
            for &(i, c) in terms {
                row[i] += c;
            }
            row[nv] = *x;
            row[nv + 1] = *y;
            row
        })
        .collect();
    const EPS: f64 = 1e-7;
    let mut r = 0;
    let mut pivot_row = vec![usize::MAX; nv];
    for c in 0..nv {
        let Some(best) = (r..m.len())
            .max_by(|&i, &j| m[i][c].abs().partial_cmp(&m[j][c].abs()).unwrap())
        else {
            break;
        };
        if m[best][c].abs() < EPS {
            continue;
        }
        m.swap(r, best);
        let pv = m[r][c];
        for v in m[r].iter_mut() {
            *v /= pv;
        }
        let prow = m[r].clone();
        for (i, row) in m.iter_mut().enumerate() {
            if i != r && row[c].abs() > 1e-12 {
                let f = row[c];
                for (v, p) in row.iter_mut().zip(&prow) {
                    *v -= f * p;
                }
                row[c] = 0.0;
            }
        }
        pivot_row[c] = r;
        r += 1;
    }
    // Leftover rows must be 0 = 0 for a consistent system.
    for row in &m[r..] {
        if row[nv].abs() > 1e-4 || row[nv + 1].abs() > 1e-4 {
            eprintln!("inconsistent system: residual {},{}", row[nv], row[nv + 1]);
        }
    }
    eprintln!("vars {nv}, rank {r}");
    let x = *idx.get("X")?;
    let pr = pivot_row[x];
    if pr == usize::MAX {
        eprintln!("X is a free variable");
        return None;
    }
    if let Some(c) = (0..nv).find(|&c| c != x && m[pr][c].abs() > EPS) {
        eprintln!("X depends on free variable {c} (coef {})", m[pr][c]);
        return None;
    }
    eprintln!("X raw = {},{}", m[pr][nv], m[pr][nv + 1]);
    Some(format!("{},{}", m[pr][nv].round() as i64, m[pr][nv + 1].round() as i64))
}

fn main() {
    let path = std::env::args().nth(1).expect("input path");
    let input = std::fs::read_to_string(path).unwrap();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input).unwrap_or_else(|| "undetermined".into()));
}

#[cfg(test)]
mod tests {
    use super::*;
    const EX: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";
    #[test]
    fn ex2() {
        // No part 2 example given; cross-check the solver on part 1's target.
        let e = EX.replace("SHOVEL", "X");
        assert_eq!(part2(&e).as_deref(), Some("10185,13797"));
    }
    #[test]
    fn ex1() {
        assert_eq!(part1(EX), "10185,13797");
    }
}
