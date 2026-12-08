//! Day 7: Lava Flows.
//!
//! Each location is defined either absolutely, relative to another location,
//! or as the midpoint of two others. Some locations have several (consistent)
//! definitions and many are never defined. Part 1 finds `SHOVEL` by forward
//! propagation to a fixpoint. Part 2 needs `X`, which propagation (even run
//! backwards) cannot reach, so the remaining instructions are solved as a
//! linear system with exact rational Gaussian elimination.

use std::collections::HashMap;

#[derive(Debug, Clone)]
enum Def {
    At(i64, i64),
    From(i64, i64, String),
    Between(String, String),
}

fn parse_pair(s: &str) -> (i64, i64) {
    let (a, b) = s.split_once(',').expect("pair");
    (a.parse().expect("num"), b.parse().expect("num"))
}

fn parse(input: &str) -> Vec<(String, Def)> {
    let mut defs = Vec::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (name, rest) = line.split_once(" is ").expect("is");
        let def = if let Some(p) = rest.strip_prefix("at ") {
            let (x, y) = parse_pair(p);
            Def::At(x, y)
        } else if let Some(p) = rest.strip_prefix("between ") {
            let (a, b) = p.split_once(" and ").expect("and");
            Def::Between(a.to_string(), b.to_string())
        } else {
            let (d, base) = rest.split_once(" from ").expect("from");
            let (dx, dy) = parse_pair(d);
            Def::From(dx, dy, base.to_string())
        };
        defs.push((name.to_string(), def));
    }
    defs
}

/// A position. Coordinates are stored as `f64`; every value is an integer
/// halved some number of times, i.e. a dyadic rational of small magnitude,
/// so the arithmetic (add, subtract, halve) is exact and `==` is reliable.
type Pos = (f64, f64);

/// Try to use one instruction. Returns `true` once the instruction is fully
/// used up (all of its locations are known and it has been checked).
///
/// Forward use computes the described location from the ones it refers to.
/// With `reverse`, an instruction can also be run backwards: if the described
/// location is known, `Y is d from X` gives `X = Y - d`, and `Z is between X
/// and Y` gives `Y = 2Z - X` once `Z` and `X` are known.
///
/// Panics if the instruction contradicts what is already known.
fn apply(name: &str, def: &Def, known: &mut HashMap<String, Pos>, reverse: bool) -> bool {
    let get = |k: &HashMap<String, Pos>, n: &str| k.get(n).copied();
    fn set(known: &mut HashMap<String, Pos>, n: &str, p: Pos) {
        if let Some(q) = known.get(n) {
            assert_eq!(*q, p, "conflicting instructions for {n}");
        } else {
            known.insert(n.to_string(), p);
        }
    }
    match def {
        Def::At(x, y) => {
            set(known, name, (*x as f64, *y as f64));
            true
        }
        Def::From(dx, dy, base) => {
            let (dx, dy) = (*dx as f64, *dy as f64);
            match (get(known, name), get(known, base)) {
                (_, Some((bx, by))) => {
                    set(known, name, (bx + dx, by + dy));
                    true
                }
                (Some((nx, ny)), None) if reverse => {
                    set(known, base, (nx - dx, ny - dy));
                    true
                }
                _ => false,
            }
        }
        Def::Between(a, b) => {
            match (get(known, name), get(known, a), get(known, b)) {
                (_, Some((ax, ay)), Some((bx, by))) => {
                    set(known, name, ((ax + bx) / 2.0, (ay + by) / 2.0));
                    true
                }
                (Some((nx, ny)), Some((ax, ay)), None) if reverse => {
                    set(known, b, (2.0 * nx - ax, 2.0 * ny - ay));
                    true
                }
                (Some((nx, ny)), None, Some((bx, by))) if reverse => {
                    set(known, a, (2.0 * nx - bx, 2.0 * ny - by));
                    true
                }
                _ => false,
            }
        }
    }
}

/// A location may be described by several instructions, and many referenced
/// locations are never described at all, so repeatedly apply every
/// instruction that can be used until nothing new is learned.
fn solve(defs: &[(String, Def)], reverse: bool) -> HashMap<String, Pos> {
    let mut known: HashMap<String, Pos> = HashMap::new();
    let mut done = vec![false; defs.len()];
    loop {
        let mut progress = false;
        for (i, (name, def)) in defs.iter().enumerate() {
            if !done[i] && apply(name, def, &mut known, reverse) {
                done[i] = true;
                progress = true;
            }
        }
        if !progress {
            break;
        }
    }
    known
}

fn locate(known: &HashMap<String, Pos>, name: &str) -> Option<String> {
    let &(x, y) = known.get(name)?;
    assert!(x.fract() == 0.0 && y.fract() == 0.0, "{name} at {x},{y}");
    Some(format!("{x},{y}"))
}

/// Exact rational number, kept normalised (positive denominator, lowest terms).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Q {
    n: i128,
    d: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

impl Q {
    const ZERO: Q = Q { n: 0, d: 1 };

    fn new(n: i128, d: i128) -> Q {
        assert!(d != 0);
        let g = gcd(n, d).max(1) * d.signum();
        Q { n: n / g, d: d / g }
    }
    fn int(n: i128) -> Q {
        Q { n, d: 1 }
    }
    fn from_f64(x: f64) -> Q {
        // Positions are dyadic rationals; scale up until integral.
        let mut d = 1i128;
        let mut v = x;
        while v.fract() != 0.0 {
            v *= 2.0;
            d *= 2;
        }
        Q::new(v as i128, d)
    }
    fn is_zero(self) -> bool {
        self.n == 0
    }
    fn add(self, o: Q) -> Q {
        Q::new(self.n * o.d + o.n * self.d, self.d * o.d)
    }
    fn sub(self, o: Q) -> Q {
        self.add(Q { n: -o.n, d: o.d })
    }
    fn mul(self, o: Q) -> Q {
        Q::new(self.n * o.n, self.d * o.d)
    }
    fn div(self, o: Q) -> Q {
        Q::new(self.n * o.d, self.d * o.n)
    }
}

/// One linear equation `sum(coef * pos[var]) = rhs`, applied to both axes.
struct Eqn {
    terms: Vec<(String, i64)>,
    rhs: (Q, Q),
}

/// Treat every instruction as a linear equation on positions, substitute the
/// positions that simple propagation already found, and solve whatever is
/// left around `target` by exact Gaussian elimination. Returns the target's
/// position if the equations determine it uniquely.
fn solve_linear(defs: &[(String, Def)], target: &str) -> Option<(Q, Q)> {
    let known = solve(defs, true);
    if let Some(&(x, y)) = known.get(target) {
        return Some((Q::from_f64(x), Q::from_f64(y)));
    }

    // Build the remaining equations in the unknown locations.
    let mut eqns: Vec<Eqn> = Vec::new();
    for (name, def) in defs {
        let raw: (Vec<(&str, i64)>, (i64, i64)) = match def {
            Def::At(..) => continue,
            Def::From(dx, dy, base) => (vec![(name, 1), (base, -1)], (*dx, *dy)),
            Def::Between(a, b) => (vec![(name, 2), (a, -1), (b, -1)], (0, 0)),
        };
        let (mut rx, mut ry) = (Q::int(raw.1 .0 as i128), Q::int(raw.1 .1 as i128));
        let mut terms: Vec<(String, i64)> = Vec::new();
        for (v, c) in raw.0 {
            if let Some(&(px, py)) = known.get(v) {
                rx = rx.sub(Q::int(c as i128).mul(Q::from_f64(px)));
                ry = ry.sub(Q::int(c as i128).mul(Q::from_f64(py)));
            } else if let Some(t) = terms.iter_mut().find(|t| t.0 == v) {
                t.1 += c;
            } else {
                terms.push((v.to_string(), c));
            }
        }
        terms.retain(|t| t.1 != 0);
        if terms.is_empty() {
            assert!(rx.is_zero() && ry.is_zero(), "contradiction in {name}");
            continue;
        }
        eqns.push(Eqn { terms, rhs: (rx, ry) });
    }

    // Keep only the equations connected to the target through unknowns.
    let mut vars: Vec<String> = vec![target.to_string()];
    let mut used = vec![false; eqns.len()];
    let mut changed = true;
    while changed {
        changed = false;
        for (i, e) in eqns.iter().enumerate() {
            if !used[i] && e.terms.iter().any(|t| vars.contains(&t.0)) {
                used[i] = true;
                changed = true;
                for t in &e.terms {
                    if !vars.contains(&t.0) {
                        vars.push(t.0.clone());
                    }
                }
            }
        }
    }
    let rows: Vec<&Eqn> = eqns.iter().zip(&used).filter(|p| *p.1).map(|p| p.0).collect();
    eprintln!(
        "linear system around {target}: {} equations, {} unknowns",
        rows.len(),
        vars.len()
    );

    // Augmented matrix: one column per unknown, then the x and y right sides.
    let nv = vars.len();
    let mut m: Vec<Vec<Q>> = rows
        .iter()
        .map(|e| {
            let mut r = vec![Q::ZERO; nv + 2];
            for (v, c) in &e.terms {
                let j = vars.iter().position(|w| w == v).unwrap();
                r[j] = Q::int(*c as i128);
            }
            r[nv] = e.rhs.0;
            r[nv + 1] = e.rhs.1;
            r
        })
        .collect();

    // Reduced row echelon form.
    let mut pivots: Vec<usize> = Vec::new(); // pivot column of each pivot row
    let mut r = 0;
    for c in 0..nv {
        let Some(p) = (r..m.len()).find(|&i| !m[i][c].is_zero()) else {
            continue;
        };
        m.swap(r, p);
        let inv = m[r][c];
        for v in m[r].iter_mut() {
            *v = v.div(inv);
        }
        for i in 0..m.len() {
            if i != r && !m[i][c].is_zero() {
                let f = m[i][c];
                for j in 0..nv + 2 {
                    let t = m[r][j].mul(f);
                    m[i][j] = m[i][j].sub(t);
                }
            }
        }
        pivots.push(c);
        r += 1;
    }
    for row in &m[r..] {
        assert!(
            row[nv].is_zero() && row[nv + 1].is_zero(),
            "inconsistent instructions"
        );
    }
    eprintln!("rank {r}, free unknowns {}", nv - r);

    // The target (column 0) is determined iff its pivot row involves no free
    // unknown.
    let pr = pivots.iter().position(|&c| c == 0)?;
    let determined = (0..nv).all(|j| j == 0 || pivots.contains(&j) || m[pr][j].is_zero());
    determined.then(|| (m[pr][nv], m[pr][nv + 1]))
}

fn locate_linear(defs: &[(String, Def)], name: &str) -> Option<String> {
    let (x, y) = solve_linear(defs, name)?;
    assert!(x.d == 1 && y.d == 1, "{name} at non-integer {x:?},{y:?}");
    Some(format!("{},{}", x.n, y.n))
}

fn part1(input: &str) -> String {
    locate(&solve(&parse(input), false), "SHOVEL").expect("SHOVEL not found")
}

fn part2(input: &str) -> String {
    let defs = parse(input);
    let fwd = solve(&defs, false);
    let both = solve(&defs, true);
    eprintln!(
        "known locations: forward {}, with reverse {}; X forward: {:?}",
        fwd.len(),
        both.len(),
        locate(&fwd, "X")
    );
    locate_linear(&defs, "X").expect("X not determined")
}

fn main() {
    let input = aoc::read_input("inputs/day-07a.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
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
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), "10185,13797");
    }

    // Neither forward nor backward propagation can place B or C here; only
    // solving the two equations together does: B = C/2, C = B + (4,2).
    #[test]
    fn linear_system() {
        let input = "A is at 0,0\nB is between A and C\nC is +4,+2 from B\nX is +1,+1 from C\n";
        let defs = parse(input);
        assert!(!solve(&defs, true).contains_key("X"));
        assert_eq!(locate_linear(&defs, "X").as_deref(), Some("9,5"));
        assert_eq!(locate_linear(&parse(EXAMPLE), "SHOVEL").as_deref(), Some("10185,13797"));
    }
}
