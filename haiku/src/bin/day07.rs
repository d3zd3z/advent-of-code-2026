//! Day 7: Lava Flows.
//!
//! Part 1: each line either places a named location at absolute coordinates,
//! offsets it from another location, or places it halfway between two others.
//! Resolve every location by repeatedly applying the rules whose anchors are
//! already known, until the target `SHOVEL` is placed.

use std::collections::HashMap;

use aoc::read_input;

type Pos = (i64, i64);

#[derive(Debug)]
enum Rule<'a> {
    At(Pos),
    Offset { from: &'a str, delta: Pos },
    Between(&'a str, &'a str),
}

/// Parse a signed pair such as `+17,-161` or `123,456`.
fn parse_pair(s: &str) -> Pos {
    let (x, y) = s
        .split_once(',')
        .unwrap_or_else(|| panic!("expected a pair, got {s:?}"));
    let x: i64 = x.trim().parse().unwrap_or_else(|e| panic!("bad x {x:?}: {e}"));
    let y: i64 = y.trim().parse().unwrap_or_else(|e| panic!("bad y {y:?}: {e}"));
    (x, y)
}

/// Parse the location instructions into (name, rule) pairs.
fn parse(input: &str) -> Vec<(&str, Rule<'_>)> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let (name, rest) = line
                .split_once(" is ")
                .unwrap_or_else(|| panic!("missing ' is ' in {line:?}"));
            let rule = if let Some(coords) = rest.strip_prefix("at ") {
                Rule::At(parse_pair(coords))
            } else if let Some(body) = rest.strip_prefix("between ") {
                let (a, b) = body
                    .split_once(" and ")
                    .unwrap_or_else(|| panic!("bad 'between' in {line:?}"));
                Rule::Between(a.trim(), b.trim())
            } else {
                let (delta, from) = rest
                    .split_once(" from ")
                    .unwrap_or_else(|| panic!("bad offset in {line:?}"));
                Rule::Offset {
                    from: from.trim(),
                    delta: parse_pair(delta),
                }
            };
            (name, rule)
        })
        .collect()
}

/// Resolve all locations reachable from the rules, by fixpoint iteration.
fn resolve<'a>(rules: &[(&'a str, Rule<'a>)]) -> HashMap<&'a str, Pos> {
    let mut known: HashMap<&str, Pos> = HashMap::new();
    loop {
        let before = known.len();
        for (name, rule) in rules {
            if known.contains_key(name) {
                continue;
            }
            let pos = match rule {
                Rule::At(p) => Some(*p),
                Rule::Offset { from, delta } => known.get(from).map(|&(x, y)| (x + delta.0, y + delta.1)),
                Rule::Between(a, b) => match (known.get(a), known.get(b)) {
                    (Some(&(ax, ay)), Some(&(bx, by))) => Some(((ax + bx) / 2, (ay + by) / 2)),
                    _ => None,
                },
            };
            if let Some(p) = pos {
                known.insert(name, p);
            }
        }
        if known.len() == before {
            return known;
        }
    }
}

/// Coordinates of the named location, formatted as `x,y`, if it can be resolved.
fn locate(input: &str, target: &str) -> Option<String> {
    let rules = parse(input);
    let known = resolve(&rules);
    known.get(target).map(|(x, y)| format!("{x},{y}"))
}

/// Part 1: the shovel's location.
fn solve(input: &str) -> String {
    locate(input, "SHOVEL").expect("SHOVEL could not be located")
}

fn main() {
    let input = read_input("inputs/day-07a.txt");
    println!("part 1: {}", solve(&input));
    match solve_system(&input, "X") {
        Some((x, y)) => println!("part 2: {},{}", x.round() as i64, y.round() as i64),
        None => println!("part 2: X not determined by the system"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), "10185,13797");
    }

    #[test]
    fn example_system() {
        let (x, y) = solve_system(EXAMPLE, "SHOVEL").expect("determined");
        assert_eq!((x.round() as i64, y.round() as i64), (10185, 13797));
    }
}

/// Solve the whole instruction set as one linear system per coordinate.
///
/// Every name is an unknown. Each line contributes one equation for `x` and
/// one for `y`: `at` pins the value, `from` says `N - M = delta`, and
/// `between` says `2Z - A - B = 0`. Gaussian elimination (RREF) then tells us
/// which names are uniquely determined by the whole system.
fn solve_system(input: &str, target: &str) -> Option<(f64, f64)> {
    let rules = parse(input);
    let mut index: HashMap<&str, usize> = HashMap::new();
    for (name, rule) in &rules {
        let n = index.len();
        index.entry(name).or_insert(n);
        match rule {
            Rule::At(_) => {}
            Rule::Offset { from, .. } => {
                let n = index.len();
                index.entry(from).or_insert(n);
            }
            Rule::Between(a, b) => {
                for s in [a, b] {
                    let n = index.len();
                    index.entry(s).or_insert(n);
                }
            }
        }
    }
    let nvars = index.len();
    let target_idx = *index.get(target)?;

    // Build rows: coefficients over variables, plus rhs for x and for y.
    let mut rows: Vec<(Vec<f64>, f64, f64)> = Vec::with_capacity(rules.len());
    for (name, rule) in &rules {
        let mut row = vec![0.0; nvars];
        let (rx, ry) = match rule {
            Rule::At((x, y)) => {
                row[index[name]] = 1.0;
                (*x as f64, *y as f64)
            }
            Rule::Offset { from, delta } => {
                row[index[name]] = 1.0;
                row[index[from]] -= 1.0;
                (delta.0 as f64, delta.1 as f64)
            }
            Rule::Between(a, b) => {
                row[index[name]] = 2.0;
                row[index[a]] -= 1.0;
                row[index[b]] -= 1.0;
                (0.0, 0.0)
            }
        };
        rows.push((row, rx, ry));
    }

    // Gauss-Jordan elimination on the coefficient matrix, carrying both rhs.
    const EPS: f64 = 1e-9;
    let mut pivot_of_col: Vec<Option<usize>> = vec![None; nvars];
    let mut r = 0;
    for c in 0..nvars {
        let best = (r..rows.len()).max_by(|&i, &j| {
            rows[i].0[c].abs().partial_cmp(&rows[j].0[c].abs()).unwrap()
        });
        let Some(p) = best.filter(|&p| rows[p].0[c].abs() > EPS) else {
            continue;
        };
        rows.swap(r, p);
        let pv = rows[r].0[c];
        for v in rows[r].0.iter_mut() {
            *v /= pv;
        }
        rows[r].1 /= pv;
        rows[r].2 /= pv;
        let pivot_row = rows[r].clone();
        for i in 0..rows.len() {
            if i == r {
                continue;
            }
            let f = rows[i].0[c];
            if f.abs() > EPS {
                for (dst, src) in rows[i].0.iter_mut().zip(&pivot_row.0) {
                    *dst -= f * src;
                }
                rows[i].1 -= f * pivot_row.1;
                rows[i].2 -= f * pivot_row.2;
            }
        }
        pivot_of_col[c] = Some(r);
        r += 1;
    }

    // Inconsistent rows: all-zero coefficients but non-zero rhs.
    for row in &rows[r..] {
        if row.1.abs() > EPS || row.2.abs() > EPS {
            eprintln!("warning: inconsistent system");
        }
    }

    // The target is determined iff its pivot row has no free-variable terms.
    let prow = pivot_of_col[target_idx]?;
    let (coef, x, y) = &rows[prow];
    let determined = coef
        .iter()
        .enumerate()
        .all(|(c, &v)| c == target_idx || v.abs() <= EPS);
    if !determined {
        eprintln!("target {target} depends on free variables");
        return None;
    }
    Some((*x, *y))
}
