//! Day 7: Lava Flows — a list of instructions locating named 2D points, either
//! absolutely (`X is at 123,456`), relative to another point (`Y is -2,+8 from
//! X`), or as the midpoint of two others (`Z is between X and Y`). Part 1 asks
//! for the coordinates of `SHOVEL`, part 2 for the coordinates of `X`.
//!
//! Strategy: parse every instruction into a map from name to its definitions.
//! For part 1, resolve `SHOVEL` recursively with memoization. The input
//! contains many unrelated instructions, some referencing names that are never
//! defined, and some names carry several definitions; a definition is usable
//! only if all of its dependencies resolve, so we try each definition of a
//! name and keep the ones that work (checking that they agree). Cycles and
//! unknown names simply make a branch fail.
//!
//! `X` cannot be resolved by evaluation alone: its dependency chain reaches
//! names that are never defined. But every instruction is a linear equation,
//! and duplicate definitions add constraints that pin down combinations of
//! otherwise-unknown points. For part 2, first evaluate everything that can be
//! evaluated (as in part 1), then build the residual linear system over the
//! remaining unknown names — one equation per instruction, with known values
//! substituted — and solve it exactly with Gauss-Jordan elimination over
//! rationals. `X` must come out uniquely determined even though some unrelated
//! names stay free.

use std::collections::{HashMap, HashSet};

/// One way of locating a named point.
#[derive(Clone, Debug)]
enum Def {
    /// `X is at x,y`
    At(i64, i64),
    /// `X is dx,dy from src`
    From(String, i64, i64),
    /// `X is between a and b` (exact midpoint)
    Between(String, String),
}

/// Parse the instructions into a map from location name to its definitions.
fn parse(input: &str) -> HashMap<String, Vec<Def>> {
    let mut defs: HashMap<String, Vec<Def>> = HashMap::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut words = line.split_whitespace();
        let name = words.next().expect("missing name").to_string();
        assert_eq!(words.next(), Some("is"), "bad line: {line}");
        let def = match words.next().expect("missing kind") {
            "at" => {
                let (x, y) = parse_pair(words.next().expect("missing coords"));
                assert!(words.next().is_none(), "bad line: {line}");
                Def::At(x, y)
            }
            "between" => {
                let a = words.next().expect("missing first point").to_string();
                assert_eq!(words.next(), Some("and"), "bad line: {line}");
                let b = words.next().expect("missing second point").to_string();
                assert!(words.next().is_none(), "bad line: {line}");
                Def::Between(a, b)
            }
            offset => {
                let (dx, dy) = parse_pair(offset);
                assert_eq!(words.next(), Some("from"), "bad line: {line}");
                let src = words.next().expect("missing source").to_string();
                assert!(words.next().is_none(), "bad line: {line}");
                Def::From(src, dx, dy)
            }
        };
        defs.entry(name).or_default().push(def);
    }
    defs
}

/// Parse a signed `x,y` pair such as `123,456` or `-2,+8`.
fn parse_pair(s: &str) -> (i64, i64) {
    let (a, b) = s.split_once(',').unwrap_or_else(|| panic!("bad pair: {s}"));
    (a.parse().expect("bad number"), b.parse().expect("bad number"))
}

/// Recursive resolver with memoization and cycle detection. Values are exact
/// rationals: "exactly halfway" can produce half-integer coordinates for some
/// (unrelated) locations, even though the asked-for answers are integers.
struct Resolver<'a> {
    defs: &'a HashMap<String, Vec<Def>>,
    memo: HashMap<String, (Frac, Frac)>,
    /// Names currently being resolved further up the call stack.
    active: HashSet<String>,
}

impl<'a> Resolver<'a> {
    fn new(defs: &'a HashMap<String, Vec<Def>>) -> Self {
        Resolver { defs, memo: HashMap::new(), active: HashSet::new() }
    }

    /// Find the coordinates of `name`, or `None` if no definition of it can be
    /// resolved (unknown name, unresolvable dependencies, or a cycle).
    fn resolve(&mut self, name: &str) -> Option<(Frac, Frac)> {
        if let Some(&p) = self.memo.get(name) {
            return Some(p);
        }
        if !self.active.insert(name.to_string()) {
            return None; // cyclic dependency: this branch fails
        }
        let mut result: Option<(Frac, Frac)> = None;
        if let Some(defs) = self.defs.get(name) {
            for def in defs.clone() {
                let p = match def {
                    Def::At(x, y) => Some((Frac::int(x as i128), Frac::int(y as i128))),
                    Def::From(src, dx, dy) => self.resolve(&src).map(|(x, y)| {
                        (x.add(Frac::int(dx as i128)), y.add(Frac::int(dy as i128)))
                    }),
                    Def::Between(a, b) => match (self.resolve(&a), self.resolve(&b)) {
                        (Some((x1, y1)), Some((x2, y2))) => {
                            let two = Frac::int(2);
                            Some((x1.add(x2).div(two), y1.add(y2).div(two)))
                        }
                        _ => None,
                    },
                };
                if let Some(p) = p {
                    if let Some(q) = result {
                        assert_eq!(p, q, "conflicting definitions for {name}");
                    }
                    result = Some(p);
                }
            }
        }
        self.active.remove(name);
        if let Some(p) = result {
            self.memo.insert(name.to_string(), p);
        }
        result
    }
}

/// Require an exact integer point (the puzzle answers are integral).
fn integer_point(p: (Frac, Frac)) -> (i64, i64) {
    assert_eq!(p.0.d, 1, "non-integer x coordinate");
    assert_eq!(p.1.d, 1, "non-integer y coordinate");
    (p.0.n as i64, p.1.n as i64)
}

fn shovel(input: &str) -> (i64, i64) {
    let defs = parse(input);
    let mut resolver = Resolver::new(&defs);
    let p = resolver.resolve("SHOVEL").expect("SHOVEL could not be located");
    integer_point(p)
}

fn part1(input: &str) -> String {
    let (x, y) = shovel(input);
    format!("{x},{y}")
}

/// Exact rational number for the linear solver (denominator kept positive).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Frac {
    n: i128,
    d: i128,
}

impl Frac {
    fn new(n: i128, d: i128) -> Self {
        assert!(d != 0);
        let g = gcd(n.unsigned_abs(), d.unsigned_abs()) as i128;
        let (mut n, mut d) = (n / g, d / g);
        if d < 0 {
            n = -n;
            d = -d;
        }
        Frac { n, d }
    }

    fn int(n: i128) -> Self {
        Frac { n, d: 1 }
    }

    fn is_zero(self) -> bool {
        self.n == 0
    }

    fn add(self, o: Self) -> Self {
        Frac::new(self.n * o.d + o.n * self.d, self.d * o.d)
    }

    fn sub(self, o: Self) -> Self {
        Frac::new(self.n * o.d - o.n * self.d, self.d * o.d)
    }

    fn mul(self, o: Self) -> Self {
        Frac::new(self.n * o.n, self.d * o.d)
    }

    fn div(self, o: Self) -> Self {
        assert!(!o.is_zero());
        Frac::new(self.n * o.d, self.d * o.n)
    }
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// Gauss-Jordan elimination to reduced row echelon form. The matrix has
/// `cols` variable columns plus one right-hand-side column. Returns the pivot
/// column of each row (`usize::MAX` for zero rows).
fn rref(mat: &mut [Vec<Frac>], cols: usize) -> Vec<usize> {
    let rows = mat.len();
    let mut pivot_of_row = vec![usize::MAX; rows];
    let mut r = 0;
    for c in 0..cols {
        if r >= rows {
            break;
        }
        let Some(p) = (r..rows).find(|&i| !mat[i][c].is_zero()) else {
            continue; // free variable column
        };
        mat.swap(r, p);
        let pv = mat[r][c];
        for j in c..=cols {
            mat[r][j] = mat[r][j].div(pv);
        }
        for i in 0..rows {
            if i != r && !mat[i][c].is_zero() {
                let f = mat[i][c];
                for j in c..=cols {
                    mat[i][j] = mat[i][j].sub(f.mul(mat[r][j]));
                }
            }
        }
        pivot_of_row[r] = c;
        r += 1;
    }
    pivot_of_row
}

/// Locate `target` by treating the instructions as a linear system. First
/// evaluate every name that direct evaluation can resolve; then solve the
/// residual equations over the remaining unknown names exactly, and require
/// that `target` is uniquely determined.
fn solve_location(input: &str, target: &str) -> (i64, i64) {
    let defs = parse(input);

    // Phase 1: evaluate everything that can be evaluated directly.
    let mut resolver = Resolver::new(&defs);
    let names: Vec<String> = defs.keys().cloned().collect();
    for name in &names {
        resolver.resolve(name);
    }
    let known = resolver.memo;
    if let Some(&p) = known.get(target) {
        return integer_point(p);
    }

    // Phase 2: collect the unknown names (defined or merely referenced).
    let mut all: HashSet<String> = HashSet::new();
    for (name, ds) in &defs {
        all.insert(name.clone());
        for def in ds {
            match def {
                Def::At(..) => {}
                Def::From(src, ..) => {
                    all.insert(src.clone());
                }
                Def::Between(a, b) => {
                    all.insert(a.clone());
                    all.insert(b.clone());
                }
            }
        }
    }
    let mut unknowns: Vec<String> = all.into_iter().filter(|n| !known.contains_key(n)).collect();
    unknowns.sort();
    let index: HashMap<&str, usize> =
        unknowns.iter().enumerate().map(|(i, n)| (n.as_str(), i)).collect();
    let u = unknowns.len();
    let ti = *index.get(target).unwrap_or_else(|| panic!("unknown target {target}"));

    // One equation per instruction, per coordinate, with known values moved
    // to the right-hand side: `sum coeff_i * unknown_i = rhs`.
    let mut mats: [Vec<Vec<Frac>>; 2] = [Vec::new(), Vec::new()];
    for (name, ds) in &defs {
        for def in ds {
            // (variable, coefficient) terms and constant offset, per axis.
            let (terms, offset): (Vec<(&str, i128)>, [i128; 2]) = match def {
                Def::At(x, y) => (vec![(name.as_str(), 1)], [*x as i128, *y as i128]),
                Def::From(src, dx, dy) => (
                    vec![(name.as_str(), 1), (src.as_str(), -1)],
                    [*dx as i128, *dy as i128],
                ),
                Def::Between(a, b) => (
                    vec![(name.as_str(), 2), (a.as_str(), -1), (b.as_str(), -1)],
                    [0, 0],
                ),
            };
            for axis in 0..2 {
                let mut row = vec![Frac::int(0); u + 1];
                let mut rhs = Frac::int(offset[axis]);
                for &(var, coeff) in &terms {
                    let coeff = Frac::int(coeff);
                    if let Some(&(vx, vy)) = known.get(var) {
                        // Known value: move coeff * value to the RHS.
                        let v = if axis == 0 { vx } else { vy };
                        rhs = rhs.sub(coeff.mul(v));
                    } else {
                        let j = index[var];
                        row[j] = row[j].add(coeff);
                    }
                }
                row[u] = rhs;
                mats[axis].push(row);
            }
        }
    }

    // Solve each coordinate system and extract the target's value.
    let mut answer = [0i64; 2];
    let mut solved: [Vec<Option<Frac>>; 2] = [vec![None; u], vec![None; u]];
    for axis in 0..2 {
        let pivots = rref(&mut mats[axis], u);
        let mat = &mats[axis];
        for (i, &pc) in pivots.iter().enumerate() {
            if pc == usize::MAX {
                assert!(mat[i][u].is_zero(), "inconsistent instructions");
                continue;
            }
            solved[axis][pc] = Some(mat[i][u]);
            if pc == ti {
                // The target must not depend on any free variable.
                for j in 0..u {
                    if j != ti {
                        assert!(mat[i][j].is_zero(), "{target} is not uniquely determined");
                    }
                }
                let v = mat[i][u];
                assert_eq!(v.d, 1, "non-integer coordinate for {target}");
                answer[axis] = v.n as i64;
            }
        }
        assert!(pivots.contains(&ti), "{target} is not determined at all");
    }

    // Sanity check: with free variables set to 0, every instruction must hold.
    let mut value: HashMap<String, (Frac, Frac)> = HashMap::new();
    for (name, &p) in &known {
        value.insert(name.clone(), p);
    }
    for (j, name) in unknowns.iter().enumerate() {
        let vx = solved[0][j].unwrap_or(Frac::int(0));
        let vy = solved[1][j].unwrap_or(Frac::int(0));
        value.insert(name.clone(), (vx, vy));
    }
    for (name, ds) in &defs {
        for def in ds {
            let (nx, ny) = value[name];
            let ok = match def {
                Def::At(x, y) => {
                    nx == Frac::int(*x as i128) && ny == Frac::int(*y as i128)
                }
                Def::From(src, dx, dy) => {
                    let (sx, sy) = value[src];
                    nx == sx.add(Frac::int(*dx as i128))
                        && ny == sy.add(Frac::int(*dy as i128))
                }
                Def::Between(a, b) => {
                    let (ax, ay) = value[a];
                    let (bx, by) = value[b];
                    nx.mul(Frac::int(2)) == ax.add(bx)
                        && ny.mul(Frac::int(2)) == ay.add(by)
                }
            };
            assert!(ok, "instruction for {name} violated by solution");
        }
    }

    (answer[0], answer[1])
}

fn part2(input: &str) -> String {
    let (x, y) = solve_location(input, "X");
    format!("{x},{y}")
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
    fn example() {
        assert_eq!(part1(EXAMPLE), "10185,13797");
    }

    /// Integer point as a rational pair, for resolver assertions.
    fn pt(x: i64, y: i64) -> (Frac, Frac) {
        (Frac::int(x as i128), Frac::int(y as i128))
    }

    /// Intermediate points from the worked example must resolve correctly.
    #[test]
    fn example_intermediates() {
        let defs = parse(EXAMPLE);
        let mut r = Resolver::new(&defs);
        assert_eq!(r.resolve("B"), Some(pt(10623, 13546)));
        assert_eq!(r.resolve("D"), Some(pt(10501, 13717)));
        assert_eq!(r.resolve("C"), Some(pt(10410, 13777)));
        // G depends on H, which is never defined: unresolvable, not an error.
        assert_eq!(r.resolve("G"), None);
        assert_eq!(r.resolve("NOPE"), None);
    }

    /// A name with several definitions resolves if any definition works, and
    /// cyclic definitions fail gracefully instead of looping forever.
    #[test]
    fn duplicate_and_cyclic_definitions() {
        let input = "\
A is at 10,20
B is +2,+2 from A
B is between A and C
C is +4,+4 from A
P is +1,+0 from Q
Q is +1,+0 from P
SHOVEL is between A and B
";
        let defs = parse(input);
        let mut r = Resolver::new(&defs);
        assert_eq!(r.resolve("B"), Some(pt(12, 22)));
        assert_eq!(r.resolve("P"), None);
        assert_eq!(r.resolve("SHOVEL"), Some(pt(11, 21)));
    }

    /// The linear solver reproduces part 1 on the worked example.
    #[test]
    fn example_via_linear_solver() {
        assert_eq!(solve_location(EXAMPLE, "SHOVEL"), (10185, 13797));
    }

    /// "Exactly halfway" can give half-integer locations; propagation must
    /// keep them exact, and an integral target built from them still works.
    #[test]
    fn half_integer_midpoints() {
        let input = "\
A is at 0,0
B is at 1,0
C is at 2,0
M is between A and B
N is between B and C
X is between M and N
";
        // M = (1/2, 0), N = (3/2, 0), X = (1, 0).
        assert_eq!(solve_location(input, "X"), (1, 0));
    }

    /// Part 2 style: a cycle of definitions that evaluation alone cannot
    /// resolve, but the linear system can: B = (A+C)/2 and C = B+(4,0) force
    /// B = A+(4,0), so X = C+(1,1) = A+(9,1).
    #[test]
    fn cyclic_definitions_solved_linearly() {
        let input = "\
A is at 10,20
B is between A and C
C is +4,+0 from B
X is +1,+1 from C
G is +0,-0 from H
";
        assert_eq!(solve_location(input, "X"), (19, 21));
    }

    /// The target can be unique even when other names stay free: U and V are
    /// only constrained through their midpoint, and duplicate definitions of
    /// T tie that midpoint to a known point.
    #[test]
    fn unique_target_with_free_variables() {
        let input = "\
A is at 0,0
P is between U and V
Q is +2,+0 from U
R is +2,+0 from V
T is between Q and R
T is +3,+0 from A
X is +0,+1 from P
";
        // T = P+(2,0) = (3,0) => P = (1,0) => X = (1,1); U, V individually free.
        assert_eq!(solve_location(input, "X"), (1, 1));
    }

    /// A genuinely underdetermined target must be rejected, not guessed.
    #[test]
    #[should_panic(expected = "not uniquely determined")]
    fn underdetermined_target_rejected() {
        let input = "\
A is at 0,0
X is between A and U
Y is +1,+0 from X
";
        solve_location(input, "X");
    }
}
