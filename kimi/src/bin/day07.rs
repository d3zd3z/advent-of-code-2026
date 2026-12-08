//! Day 7: Lava Flows
//!
//! The input is a set of instructions describing named 2D locations:
//! absolute (`X is at 123,456`), relative (`Y is -2,+8 from X`) and midpoint
//! (`Z is between X and Y`). Locations may be described by more than one
//! instruction; all instructions are assumed true, so duplicate descriptions
//! must agree. Find the coordinates of `SHOVEL`.
//!
//! Approach: repeatedly resolve every location whose description(s) reference
//! only already-known locations, until a fixpoint. Coordinates are exact
//! dyadic rationals (halving keeps denominators a power of two), reduced
//! after every operation so integral values stay small.

use std::collections::HashMap;

/// Exact dyadic rational: value = num / 2^shift, kept reduced.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Rat {
    num: i128,
    shift: u32,
}

impl Rat {
    fn from_int(v: i64) -> Rat {
        Rat { num: v as i128, shift: 0 }
    }

    fn add(self, other: Rat) -> Rat {
        let s = self.shift.max(other.shift);
        let a = self.num << (s - self.shift);
        let b = other.num << (s - other.shift);
        Rat { num: a + b, shift: s }.reduced()
    }

    fn add_int(self, d: i64) -> Rat {
        self.add(Rat::from_int(d))
    }

    fn half(self) -> Rat {
        Rat { num: self.num, shift: self.shift + 1 }.reduced()
    }

    fn double(self) -> Rat {
        Rat { num: self.num * 2, shift: self.shift }.reduced()
    }

    fn neg(self) -> Rat {
        Rat { num: -self.num, shift: self.shift }
    }

    fn sub(self, other: Rat) -> Rat {
        self.add(other.neg())
    }

    fn reduced(mut self) -> Rat {
        while self.shift > 0 && self.num % 2 == 0 {
            self.num /= 2;
            self.shift -= 1;
        }
        self
    }

    fn as_int(&self) -> Option<i128> {
        (self.shift == 0).then_some(self.num)
    }
}

impl std::fmt::Display for Rat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.as_int() {
            Some(v) => write!(f, "{v}"),
            None => write!(f, "{}/{}", self.num, 1u128 << self.shift),
        }
    }
}

type Point = (Rat, Rat);

/// One way of describing a location.
#[derive(Debug)]
enum Def {
    At(i64, i64),
    Offset(i64, i64, String),
    Between(String, String),
}

/// Parse the instructions into a map from location name to its descriptions.
fn parse(input: &str) -> HashMap<String, Vec<Def>> {
    let mut defs: HashMap<String, Vec<Def>> = HashMap::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (name, rest) = line
            .split_once(" is ")
            .unwrap_or_else(|| panic!("bad line: {line}"));
        let def = if let Some(coords) = rest.strip_prefix("at ") {
            let (x, y) = coords.split_once(',').unwrap();
            Def::At(x.trim().parse().unwrap(), y.trim().parse().unwrap())
        } else if let Some((off, from)) = rest.split_once(" from ") {
            let (dx, dy) = off.split_once(',').unwrap();
            Def::Offset(
                dx.trim().parse().unwrap(),
                dy.trim().parse().unwrap(),
                from.trim().to_string(),
            )
        } else if let Some(between) = rest.strip_prefix("between ") {
            let (a, b) = between.split_once(" and ").unwrap();
            Def::Between(a.trim().to_string(), b.trim().to_string())
        } else {
            panic!("bad line: {line}");
        };
        defs.entry(name.to_string()).or_default().push(def);
    }
    defs
}

/// Resolve every location reachable from anchored descriptions. Duplicate
/// descriptions of the same location must agree; conflicts are reported.
fn resolve(defs: &HashMap<String, Vec<Def>>) -> (HashMap<String, Point>, Vec<String>) {
    let mut known: HashMap<String, Point> = HashMap::new();
    let mut conflicts = Vec::new();
    let mut progress = true;
    while progress {
        progress = false;
        for (name, dlist) in defs {
            for d in dlist {
                let p = match d {
                    Def::At(x, y) => Some((Rat::from_int(*x), Rat::from_int(*y))),
                    Def::Offset(dx, dy, from) => known
                        .get(from)
                        .map(|&(x, y)| (x.add_int(*dx), y.add_int(*dy))),
                    Def::Between(a, b) => match (known.get(a), known.get(b)) {
                        (Some(&(ax, ay)), Some(&(bx, by))) => {
                            Some((ax.add(bx).half(), ay.add(by).half()))
                        }
                        _ => None,
                    },
                };
                if let Some(p) = p {
                    match known.get(name) {
                        None => {
                            known.insert(name.clone(), p);
                            progress = true;
                        }
                        Some(&q) if p != q => conflicts.push(format!(
                            "{name}: {p:?} vs {q:?}"
                        )),
                        _ => {}
                    }
                }
            }
        }
    }
    (known, conflicts)
}

/// Resolve locations using every equation in *both* directions: an offset
/// fixes either endpoint from the other, and a `between` fixes any one of
/// its three points from the other two. Duplicate descriptions then let
/// anchored regions bleed into otherwise unanchored cycles.
fn resolve_full(defs: &HashMap<String, Vec<Def>>) -> (HashMap<String, Point>, Vec<String>) {
    let mut known: HashMap<String, Point> = HashMap::new();
    let mut conflicts = Vec::new();

    let mut learn = |name: &str, p: Point, known: &mut HashMap<String, Point>| -> bool {
        match known.get(name) {
            None => {
                known.insert(name.to_string(), p);
                true
            }
            Some(&q) => {
                if p != q {
                    conflicts.push(format!("{name}: {p:?} vs {q:?}"));
                }
                false
            }
        }
    };

    let mut progress = true;
    while progress {
        progress = false;
        for (name, dlist) in defs {
            for d in dlist {
                match d {
                    Def::At(x, y) => {
                        progress |= learn(name, (Rat::from_int(*x), Rat::from_int(*y)), &mut known);
                    }
                    Def::Offset(dx, dy, from) => {
                        // name = from + d  <=>  from = name - d
                        if let Some(&(x, y)) = known.get(from) {
                            let p = (x.add_int(*dx), y.add_int(*dy));
                            progress |= learn(name, p, &mut known);
                        }
                        if let Some(&(x, y)) = known.get(name) {
                            let p = (x.add_int(-*dx), y.add_int(-*dy));
                            progress |= learn(from, p, &mut known);
                        }
                    }
                    Def::Between(a, b) => {
                        // 2*name = a + b: any two determine the third.
                        let mid = known.get(name).copied();
                        let pa = known.get(a).copied();
                        let pb = known.get(b).copied();
                        if let (Some((ax, ay)), Some((bx, by))) = (pa, pb) {
                            let p = (ax.add(bx).half(), ay.add(by).half());
                            progress |= learn(name, p, &mut known);
                        }
                        if let (Some((zx, zy)), Some((bx, by))) = (mid, pb) {
                            let p = (zx.double().sub(bx), zy.double().sub(by));
                            progress |= learn(a, p, &mut known);
                        }
                        if let (Some((zx, zy)), Some((ax, ay))) = (mid, pa) {
                            let p = (zx.double().sub(ax), zy.double().sub(ay));
                            progress |= learn(b, p, &mut known);
                        }
                    }
                }
            }
        }
    }
    (known, conflicts)
}

// ---------- exact rational arithmetic ----------

fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a.abs()
}

/// Exact rational, kept reduced with a positive denominator.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Frac {
    num: i128,
    den: i128,
}

impl Frac {
    fn new(num: i128, den: i128) -> Frac {
        assert!(den != 0, "zero denominator");
        let (num, den) = if den < 0 { (-num, -den) } else { (num, den) };
        let g = gcd(num, den);
        Frac { num: num / g, den: den / g }
    }

    fn int(v: i128) -> Frac {
        Frac { num: v, den: 1 }
    }

    fn zero() -> Frac {
        Frac::int(0)
    }

    fn is_zero(&self) -> bool {
        self.num == 0
    }

    fn add(self, o: Frac) -> Frac {
        let g = gcd(self.den, o.den);
        let n = self
            .num
            .checked_mul(o.den / g)
            .and_then(|a| o.num.checked_mul(self.den / g).and_then(|b| a.checked_add(b)))
            .expect("i128 overflow in Frac::add");
        Frac::new(n, self.den / g * o.den)
    }

    fn neg(self) -> Frac {
        Frac { num: -self.num, den: self.den }
    }

    fn sub(self, o: Frac) -> Frac {
        self.add(o.neg())
    }

    fn mul(self, o: Frac) -> Frac {
        // Cross-reduce first to keep numbers small.
        let g1 = gcd(self.num, o.den);
        let g2 = gcd(o.num, self.den);
        let n = (self.num / g1)
            .checked_mul(o.num / g2)
            .expect("i128 overflow in Frac::mul");
        let d = (self.den / g2)
            .checked_mul(o.den / g1)
            .expect("i128 overflow in Frac::mul");
        Frac::new(n, d)
    }

    fn div(self, o: Frac) -> Frac {
        assert!(!o.is_zero(), "division by zero");
        self.mul(Frac { num: o.den, den: o.num })
    }
}

impl std::fmt::Display for Frac {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

fn rat_to_frac(r: Rat) -> Frac {
    Frac::new(r.num, 1i128 << r.shift)
}

// ---------- exact linear solve ----------

/// The instruction system restricted to locations that propagation could
/// not fix, as sparse linear rows (one per instruction, two right-hand
/// sides: x and y).
struct System {
    names: Vec<String>,
    rows: Vec<(Vec<(usize, Frac)>, Frac, Frac)>,
    target: usize,
}

/// Build the linear equation system over the still-unknown locations. Each
/// instruction is a linear equation with integer coefficients
/// (`Y - F = d`, `2Z - A - B = 0`), independent per coordinate.
fn build_system(
    defs: &HashMap<String, Vec<Def>>,
    known: &HashMap<String, Point>,
    target: &str,
) -> Option<System> {
    let mut index: HashMap<&str, usize> = HashMap::new();
    let mut names: Vec<String> = Vec::new();
    let mut rows: Vec<(Vec<(usize, Frac)>, Frac, Frac)> = Vec::new();
    for (name, dlist) in defs {
        for d in dlist {
            let mut terms: Vec<(&str, i128)> = Vec::new();
            let (mut rx, mut ry) = (Frac::zero(), Frac::zero());
            match d {
                Def::At(x, y) => {
                    if known.contains_key(name.as_str()) {
                        continue; // already fixed (and verified consistent)
                    }
                    terms.push((name, 1));
                    rx = Frac::int(*x as i128);
                    ry = Frac::int(*y as i128);
                }
                Def::Offset(dx, dy, from) => {
                    // name - from = (dx, dy)
                    terms.push((name, 1));
                    terms.push((from, -1));
                    rx = Frac::int(*dx as i128);
                    ry = Frac::int(*dy as i128);
                }
                Def::Between(a, b) => {
                    // 2*name - a - b = 0
                    terms.push((name, 2));
                    terms.push((a, -1));
                    terms.push((b, -1));
                }
            }
            // Fold known locations into the right-hand side.
            let mut sparse: Vec<(usize, Frac)> = Vec::new();
            for (n, c) in terms {
                if let Some(&(vx, vy)) = known.get(n) {
                    let cf = Frac::int(c);
                    rx = rx.sub(cf.mul(rat_to_frac(vx)));
                    ry = ry.sub(cf.mul(rat_to_frac(vy)));
                } else {
                    let idx = *index.entry(n).or_insert_with(|| {
                        names.push(n.to_string());
                        names.len() - 1
                    });
                    sparse.push((idx, Frac::int(c)));
                }
            }
            if sparse.is_empty() {
                continue; // fully known equation: consistency already checked
            }
            rows.push((sparse, rx, ry));
        }
    }
    let &target = index.get(target)?;
    Some(System { names, rows, target })
}

/// Solve the full instruction system for `target`, folding in the values that
/// bidirectional propagation already found. Returns `Some((x, y))` iff
/// `target` is uniquely determined by the equations.
fn solve_for(
    defs: &HashMap<String, Vec<Def>>,
    known: &HashMap<String, Point>,
    target: &str,
) -> Option<(Frac, Frac)> {
    let system = build_system(defs, known, target)?;
    let System { names, rows, target: tidx } = system;

    // Restrict to the connected component of the target in the
    // variable/equation bipartite graph.
    let mut var_rows: Vec<Vec<usize>> = vec![Vec::new(); names.len()];
    for (i, (sparse, _, _)) in rows.iter().enumerate() {
        for &(v, _) in sparse {
            var_rows[v].push(i);
        }
    }
    let mut var_mark = vec![false; names.len()];
    let mut row_mark = vec![false; rows.len()];
    let mut stack = vec![tidx];
    var_mark[tidx] = true;
    while let Some(v) = stack.pop() {
        for &r in &var_rows[v] {
            if !row_mark[r] {
                row_mark[r] = true;
                for &(v2, _) in &rows[r].0 {
                    if !var_mark[v2] {
                        var_mark[v2] = true;
                        stack.push(v2);
                    }
                }
            }
        }
    }

    // Dense matrix for the component, with two right-hand-side columns.
    let mut remap = vec![usize::MAX; names.len()];
    let mut nvars = 0;
    for (v, marked) in var_mark.iter().enumerate() {
        if *marked {
            remap[v] = nvars;
            nvars += 1;
        }
    }
    let w = nvars + 2;
    let nrows = row_mark.iter().filter(|&&b| b).count();
    let mut mat: Vec<Vec<Frac>> = vec![vec![Frac::zero(); w]; nrows];
    let mut i = 0;
    for (r, marked) in row_mark.iter().enumerate() {
        if !marked {
            continue;
        }
        let (sparse, rx, ry) = &rows[r];
        for &(v, c) in sparse {
            let e = &mut mat[i][remap[v]];
            *e = e.add(c);
        }
        mat[i][nvars] = *rx;
        mat[i][nvars + 1] = *ry;
        i += 1;
    }
    eprintln!("X linear component: {nvars} variables, {nrows} equations");

    // Gauss-Jordan elimination, keeping the pivot rows unnormalized. Pivot on
    // the simplest available entry to limit number growth.
    let mut pivot_row: Vec<Option<usize>> = vec![None; nvars];
    let mut row = 0;
    for col in 0..nvars {
        let Some(p) = (row..nrows)
            .filter(|&r| !mat[r][col].is_zero())
            .min_by_key(|&r| (mat[r][col].den, mat[r][col].num.abs()))
        else {
            continue;
        };
        mat.swap(row, p);
        let piv = mat[row][col];
        for r in 0..nrows {
            if r != row && !mat[r][col].is_zero() {
                let factor = mat[r][col].div(piv);
                for c in col..w {
                    let v = mat[row][c].mul(factor);
                    mat[r][c] = mat[r][c].sub(v);
                }
            }
        }
        pivot_row[col] = Some(row);
        row += 1;
        if row == nrows {
            break;
        }
    }
    // Any all-coefficient-zero row must have a zero right-hand side.
    for r in 0..nrows {
        if mat[r][..nvars].iter().all(|c| c.is_zero()) {
            assert!(
                mat[r][nvars].is_zero() && mat[r][nvars + 1].is_zero(),
                "inconsistent equation system"
            );
        }
    }

    // The target is uniquely determined iff its pivot row has zeros in every
    // non-pivot (free) column.
    let pr = pivot_row[remap[tidx]]?;
    for c in 0..nvars {
        if pivot_row[c].is_none() && !mat[pr][c].is_zero() {
            return None;
        }
    }
    let piv = mat[pr][remap[tidx]];
    Some((mat[pr][nvars].div(piv), mat[pr][nvars + 1].div(piv)))
}

/// Coordinates of `SHOVEL`, formatted as `x,y`.
fn shovel(input: &str) -> String {
    let defs = parse(input);
    let (known, conflicts) = resolve(&defs);
    assert!(conflicts.is_empty(), "conflicting instructions: {conflicts:?}");
    let (x, y) = known.get("SHOVEL").expect("SHOVEL could not be resolved");
    format!("{x},{y}")
}

fn main() {
    let input = aoc::read_input("inputs/day-07a.txt");
    let defs = parse(&input);
    let (known, conflicts) = resolve(&defs);
    eprintln!(
        "part 1: resolved {}/{} locations, {} conflicts",
        known.len(),
        defs.len(),
        conflicts.len()
    );
    println!("Part 1: {}", shovel(&input));

    // Part 2: bidirectional inference, then an exact linear solve for X.
    let (known, conflicts) = resolve_full(&defs);
    eprintln!(
        "part 2: resolved {}/{} locations, {} conflicts",
        known.len(),
        defs.len(),
        conflicts.len()
    );
    for c in conflicts.iter().take(10) {
        eprintln!("  conflict: {c}");
    }
    // Bidirectional inference must not move SHOVEL.
    assert_eq!(
        resolve(&defs).0.get("SHOVEL"),
        known.get("SHOVEL"),
        "SHOVEL moved under bidirectional inference"
    );
    match solve_for(&defs, &known, "X") {
        Some((x, y)) => println!("Part 2: {x},{y}"),
        None => println!("Part 2: X is not uniquely determined"),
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
    fn example_shovel() {
        assert_eq!(shovel(EXAMPLE), "10185,13797");
    }

    #[test]
    fn backward_inference() {
        // X has no description of its own; it can only be found by working
        // backwards through the `between` (M = midpoint of A and X).
        let input = "\
A is at 0,0
M is between A and X
M is +1,+1 from C
C is at 2,2
";
        let defs = parse(input);
        let (known, conflicts) = resolve_full(&defs);
        assert!(conflicts.is_empty());
        let (x, y) = known["X"];
        assert_eq!((x.as_int(), y.as_int()), (Some(6), Some(6)));
    }

    #[test]
    fn backward_offset() {
        // Q is found from P rather than the other way round.
        let input = "\
P is +5,+5 from Q
P is at 15,15
";
        let defs = parse(input);
        let (known, conflicts) = resolve_full(&defs);
        assert!(conflicts.is_empty());
        let (x, y) = known["Q"];
        assert_eq!((x.as_int(), y.as_int()), (Some(10), Some(10)));
    }

    #[test]
    fn full_resolution_matches_forward_on_example() {
        let defs = parse(EXAMPLE);
        let (known, conflicts) = resolve_full(&defs);
        assert!(conflicts.is_empty());
        let (x, y) = known["SHOVEL"];
        assert_eq!(format!("{x},{y}"), "10185,13797");
    }

    #[test]
    fn solver_breaks_cycles() {
        // X = B + (2,2) and B = midpoint(X, C) with C at the origin:
        // pairwise propagation is stuck, but solving gives B = (2,2),
        // X = (4,4).
        let input = "\
X is +2,+2 from B
B is between X and C
C is at 0,0
";
        let defs = parse(input);
        let (known, conflicts) = resolve_full(&defs);
        assert!(conflicts.is_empty());
        assert!(!known.contains_key("X"), "cycle should resist propagation");
        let (x, y) = solve_for(&defs, &known, "X").expect("X should be determined");
        assert_eq!((x, y), (Frac::int(4), Frac::int(4)));
    }

    /// Independent floating-point solve of the same system, used only to
    /// cross-check the exact rational solver.
    fn solve_for_f64(
        defs: &HashMap<String, Vec<Def>>,
        known: &HashMap<String, Point>,
        target: &str,
    ) -> Option<(f64, f64)> {
        let system = build_system(defs, known, target)?;
        let n = system.names.len();
        let m = system.rows.len();
        let w = n + 2;
        let mut mat = vec![vec![0.0f64; w]; m];
        for (i, (sparse, rx, ry)) in system.rows.iter().enumerate() {
            for &(v, c) in sparse {
                mat[i][v] += c.num as f64 / c.den as f64;
            }
            mat[i][n] = rx.num as f64 / rx.den as f64;
            mat[i][n + 1] = ry.num as f64 / ry.den as f64;
        }
        let mut pivot_of: Vec<Option<usize>> = vec![None; n];
        let mut row = 0;
        for col in 0..n {
            let Some(p) = (row..m)
                .filter(|&r| mat[r][col].abs() > 1e-9)
                .max_by(|&a, &b| mat[a][col].abs().total_cmp(&mat[b][col].abs()))
            else {
                continue;
            };
            mat.swap(row, p);
            let piv = mat[row][col];
            for r in 0..m {
                if r != row && mat[r][col].abs() > 1e-9 {
                    let f = mat[r][col] / piv;
                    for c in col..w {
                        mat[r][c] -= f * mat[row][c];
                    }
                }
            }
            pivot_of[col] = Some(row);
            row += 1;
            if row == m {
                break;
            }
        }
        let t = system.target;
        let pr = pivot_of[t]?;
        for c in 0..n {
            if pivot_of[c].is_none() && mat[pr][c].abs() > 1e-6 {
                return None;
            }
        }
        Some((mat[pr][n] / mat[pr][t], mat[pr][n + 1] / mat[pr][t]))
    }

    #[test]
    #[ignore = "slower cross-check on the real input"]
    fn input_cross_check_f64_vs_exact() {
        let input = std::fs::read_to_string("inputs/day-07a.txt").unwrap();
        let defs = parse(&input);
        let (known, conflicts) = resolve_full(&defs);
        assert!(conflicts.is_empty());
        let (ex, ey) = solve_for(&defs, &known, "X").expect("X should be determined");
        assert_eq!((ex.den, ey.den), (1, 1), "expected integral coordinates");
        let (ax, ay) = solve_for_f64(&defs, &known, "X").expect("X determined (f64)");
        assert!(
            (ax - ex.num as f64).abs() < 1e-6 && (ay - ey.num as f64).abs() < 1e-6,
            "f64 solve ({ax},{ay}) disagrees with exact solve ({ex},{ey})"
        );
        // SHOVEL must still be at the part 1 spot.
        let (sx, sy) = known["SHOVEL"];
        assert_eq!(format!("{sx},{sy}"), "13156,13841");
    }
}
