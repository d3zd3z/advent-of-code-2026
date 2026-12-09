//! Day 7: Lava Flows.
//! Part 1: the hat instructions place 2D locations with three kinds of rules:
//!         `X is at 123,456`, `Y is +dx,+dy from X`, and
//!         `Z is between X and Y` (exactly halfway). Rules may appear in any
//!         order, some locations have several (redundant) descriptions, and
//!         many rules are irrelevant; resolve everything and report the
//!         SHOVEL coordinates.
//! Part 2: the barrel was buried under the giant `X`. The location named `X`
//!         is not pinned down by following rules forward: its cluster of
//!         instructions is connected to the anchors only through derived
//!         relations (e.g. four rules imply `QRVB = GP + (54,10)` without
//!         determining any of the intermediate locations). Every rule is
//!         therefore treated as a linear equation over exact rationals —
//!         `A = p`, `B - A = d`, `2Z - A - B = 0` — and the whole system is
//!         solved by Gaussian elimination. A location's coordinates are the
//!         answer when the elimination shows them to be implied by the
//!         equations (the same value in every solution).

use std::collections::{BTreeMap, HashMap, HashSet};

use aoc::read_input;

/// One instruction, as a linear equation over location coordinates.
#[derive(Clone, Debug)]
enum Rule {
    /// `A is at x,y`  =>  A = (x,y)
    At { name: String, x: i64, y: i64 },
    /// `B is +dx,+dy from A`  =>  B - A = (dx,dy)
    From { name: String, dx: i64, dy: i64, base: String },
    /// `Z is between A and B`  =>  2Z - A - B = 0
    Between { name: String, a: String, b: String },
}

impl Rule {
    fn name(&self) -> &str {
        match self {
            Rule::At { name, .. } | Rule::From { name, .. } | Rule::Between { name, .. } => name,
        }
    }

    /// The other locations this rule mentions.
    fn deps(&self) -> Vec<&str> {
        match self {
            Rule::At { .. } => vec![],
            Rule::From { base, .. } => vec![base],
            Rule::Between { a, b, .. } => vec![a, b],
        }
    }
}

fn parse_input(input: &str) -> Vec<Rule> {
    let mut rules = Vec::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (name, rest) = line
            .split_once(" is ")
            .unwrap_or_else(|| panic!("malformed instruction line: {line:?}"));
        let name = name.to_string();
        let rule = if let Some(coords) = rest.strip_prefix("at ") {
            let (x, y) = coords.split_once(',').expect("coordinates with a comma");
            Rule::At {
                x: x.trim().parse().expect("x coordinate"),
                y: y.trim().parse().expect("y coordinate"),
                name,
            }
        } else if let Some((offset, base)) = rest.split_once(" from ") {
            let (dx, dy) = offset
                .split_once(',')
                .unwrap_or_else(|| panic!("offset with a comma: {line:?}"));
            Rule::From {
                dx: dx.parse().expect("dx"),
                dy: dy.parse().expect("dy"),
                base: base.trim().to_string(),
                name,
            }
        } else if let Some(pair) = rest.strip_prefix("between ") {
            let (a, b) = pair
                .split_once(" and ")
                .unwrap_or_else(|| panic!("between pair with 'and': {line:?}"));
            Rule::Between {
                a: a.trim().to_string(),
                b: b.trim().to_string(),
                name,
            }
        } else {
            panic!("unrecognized instruction: {line:?}");
        };
        rules.push(rule);
    }
    rules
}

// ---------------------------------------------------------------------------
// Exact rational arithmetic (for Gaussian elimination)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Frac {
    num: i128,
    den: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Frac {
    fn new(num: i128, den: i128) -> Frac {
        assert_ne!(den, 0, "zero denominator");
        let (num, den) = if den < 0 { (-num, -den) } else { (num, den) };
        if num == 0 {
            return Frac { num: 0, den: 1 };
        }
        let g = gcd(num, den);
        Frac { num: num / g, den: den / g }
    }

    fn from_i(i: i128) -> Frac {
        Frac { num: i, den: 1 }
    }

    fn is_zero(&self) -> bool {
        self.num == 0
    }

    fn sub(&self, o: Frac) -> Frac {
        Frac::new(
            self.num.checked_mul(o.den).and_then(|a| a.checked_sub(o.num.checked_mul(self.den)?))
                .expect("fraction overflow"),
            self.den.checked_mul(o.den).expect("fraction overflow"),
        )
    }

    fn mul(&self, o: Frac) -> Frac {
        Frac::new(
            self.num.checked_mul(o.num).expect("fraction overflow"),
            self.den.checked_mul(o.den).expect("fraction overflow"),
        )
    }

    fn div(&self, o: Frac) -> Frac {
        Frac::new(
            self.num.checked_mul(o.den).expect("fraction overflow"),
            self.den.checked_mul(o.num).expect("fraction overflow"),
        )
    }
}

/// A sparse row of coefficients; the right-hand side is stored separately.
type Row = BTreeMap<usize, Frac>;

/// Reduce an augmented sparse system (coefficient rows + right-hand sides)
/// to reduced row echelon form. Returns the pivot columns (row `i` has the
/// pivot `pivot_cols[i]`), the reduced rows, and the right-hand sides.
fn rref(mut rows: Vec<Row>, mut rhs: Vec<Frac>, n: usize) -> (Vec<usize>, Vec<Row>, Vec<Frac>) {
    let m = rows.len();
    let mut pivot_cols = Vec::new();
    let mut pivot_row = 0usize;
    for col in 0..n {
        if pivot_row >= m {
            break;
        }
        let Some(pr) = (pivot_row..m).find(|&r| rows[r].get(&col).is_some_and(|v| !v.is_zero()))
        else {
            continue;
        };
        rows.swap(pivot_row, pr);
        rhs.swap(pivot_row, pr);
        let p = rows[pivot_row][&col];
        for (_, v) in rows[pivot_row].iter_mut() {
            *v = v.div(p);
        }
        rhs[pivot_row] = rhs[pivot_row].div(p);
        let piv_row: Vec<(usize, Frac)> = rows[pivot_row].iter().map(|(&k, &v)| (k, v)).collect();
        for r in 0..m {
            if r == pivot_row {
                continue;
            }
            if let Some(f) = rows[r].get(&col).copied() {
                if !f.is_zero() {
                    for &(k, v) in &piv_row {
                        let e = rows[r].entry(k).or_insert(Frac::from_i(0));
                        *e = e.sub(f.mul(v));
                        if e.is_zero() {
                            rows[r].remove(&k);
                        }
                    }
                    rhs[r] = rhs[r].sub(f.mul(rhs[pivot_row]));
                    rows[r].remove(&col);
                }
            }
        }
        pivot_cols.push(col);
        pivot_row += 1;
    }
    (pivot_cols, rows, rhs)
}

// ---------------------------------------------------------------------------
// Forward constraint propagation (an independent second method, used for
// cross-checking part 1)
// ---------------------------------------------------------------------------

/// A coordinate as an exact rational `num / 2^den_pow`, normalized so the
/// representation is canonical (either `den_pow == 0` or `num` is odd).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Pt {
    num: i128,
    den_pow: u32,
}

/// Largest power-of-two denominator we allow; keeps shifts well within i128.
const MAX_DEN_POW: u32 = 60;

impl Pt {
    fn new(num: i128, den_pow: u32) -> Pt {
        let mut num = num;
        let mut den_pow = den_pow;
        while den_pow > 0 && num % 2 == 0 {
            num /= 2;
            den_pow -= 1;
        }
        Pt { num, den_pow }
    }

    fn from_int(x: i64, y: i64) -> (Pt, Pt) {
        (Pt::new(x as i128, 0), Pt::new(y as i128, 0))
    }

    fn add(self, o: Pt) -> Option<Pt> {
        let d = self.den_pow.max(o.den_pow);
        let a = self.num.checked_shl(d - self.den_pow)?;
        let b = o.num.checked_shl(d - o.den_pow)?;
        Some(Pt::new(a.checked_add(b)?, d))
    }

    fn sub(self, o: Pt) -> Option<Pt> {
        let d = self.den_pow.max(o.den_pow);
        let a = self.num.checked_shl(d - self.den_pow)?;
        let b = o.num.checked_shl(d - o.den_pow)?;
        Some(Pt::new(a.checked_sub(b)?, d))
    }

    /// (self + o) / 2
    fn half(self, o: Pt) -> Option<Pt> {
        let s = self.add(o)?;
        if s.den_pow + 1 > MAX_DEN_POW {
            return None;
        }
        Some(Pt::new(s.num, s.den_pow + 1))
    }

    fn double(self) -> Pt {
        Pt::new(self.num * 2, self.den_pow)
    }

    fn to_int(self) -> Option<i64> {
        if self.den_pow == 0 {
            return i64::try_from(self.num).ok();
        }
        let den = 1i128.checked_shl(self.den_pow)?;
        if self.num % den != 0 {
            return None;
        }
        i64::try_from(self.num / den).ok()
    }

    fn is_int(&self) -> bool {
        self.to_int().is_some()
    }
}

type Pos = (Pt, Pt);

fn pair(ax: Option<Pt>, ay: Option<Pt>) -> Option<Pos> {
    Some((ax?, ay?))
}

/// The resolved position of every location that constraint propagation could
/// pin down.
type Resolved = HashMap<String, Pos>;

struct Propagator {
    lattice_only: bool,
    pos: Resolved,
}

impl Propagator {
    /// Assign `name = val` unless it is already assigned (in which case the
    /// value must agree). With `lattice_only`, values that are not whole
    /// numbers are never assigned. Returns whether a new location was pinned
    /// down.
    fn assign(&mut self, name: &str, val: Option<Pos>) -> bool {
        let Some(val) = val else { return false };
        if self.lattice_only && !(val.0.is_int() && val.1.is_int()) {
            return false;
        }
        match self.pos.get(name) {
            Some(old) => {
                assert_eq!(*old, val, "contradictory equations for {name}");
                false
            }
            None => {
                self.pos.insert(name.to_string(), val);
                true
            }
        }
    }

    /// Apply every rule as an equation until no location gains a new value:
    /// a rule fires as soon as all but one of its locations are known.
    fn run(&mut self, rules: &[Rule]) -> Resolved {
        loop {
            let mut progress = false;
            for rule in rules {
                match rule {
                    Rule::At { name, x, y } => {
                        progress |= self.assign(name, Some(Pt::from_int(*x, *y)));
                    }
                    Rule::From { name, dx, dy, base } => {
                        let (dx, dy) = Pt::from_int(*dx, *dy);
                        if let Some(b) = self.pos.get(base).copied() {
                            progress |= self.assign(name, pair(b.0.add(dx), b.1.add(dy)));
                        } else if let Some(n) = self.pos.get(name).copied() {
                            progress |= self.assign(base, pair(n.0.sub(dx), n.1.sub(dy)));
                        }
                    }
                    Rule::Between { name, a, b } => {
                        let (av, bv) = (self.pos.get(a).copied(), self.pos.get(b).copied());
                        let nv = self.pos.get(name).copied();
                        if let (Some(av), Some(bv)) = (av, bv) {
                            // Z = (A + B) / 2
                            progress |= self.assign(name, pair(av.0.half(bv.0), av.1.half(bv.1)));
                        } else if let (Some(nv), Some(bv)) = (nv, bv) {
                            // A = 2*Z - B
                            progress |= self.assign(
                                a,
                                pair(nv.0.double().sub(bv.0), nv.1.double().sub(bv.1)),
                            );
                        } else if let (Some(nv), Some(av)) = (nv, av) {
                            // B = 2*Z - A
                            progress |= self.assign(
                                b,
                                pair(nv.0.double().sub(av.0), nv.1.double().sub(av.1)),
                            );
                        }
                    }
                }
            }
            if !progress {
                return std::mem::take(&mut self.pos);
            }
        }
    }
}

/// Check that every rule whose locations are all known holds for the
/// resolved positions, then return location `name`'s coordinates as whole
/// numbers. Used by the propagation cross-check.
fn checked_propagated(rules: &[Rule], pos: &Resolved, name: &str) -> (i64, i64) {
    for rule in rules {
        let all_known = pos.contains_key(rule.name())
            && rule.deps().iter().all(|d| pos.contains_key(*d));
        if !all_known {
            continue;
        }
        let value = match rule {
            Rule::At { x, y, .. } => Pt::from_int(*x, *y),
            Rule::From { dx, dy, base, .. } => {
                let (bx, by) = pos[base];
                let (dx, dy) = Pt::from_int(*dx, *dy);
                pair(bx.add(dx), by.add(dy)).unwrap()
            }
            Rule::Between { a, b, .. } => {
                let (ax, ay) = pos[a];
                let (bx, by) = pos[b];
                pair(ax.half(bx), ay.half(by)).unwrap()
            }
        };
        let assigned = pos[rule.name()];
        assert_eq!(assigned, value, "rule {rule:?} contradicts resolved positions");
    }
    let (nx, ny) = *pos.get(name).unwrap_or_else(|| panic!("{name} is resolvable"));
    (
        nx.to_int().unwrap_or_else(|| panic!("{name} x is not a whole number")),
        ny.to_int().unwrap_or_else(|| panic!("{name} y is not a whole number")),
    )
}

// ---------------------------------------------------------------------------
// The canonical solver: exact linear algebra over the target's component
// ---------------------------------------------------------------------------

/// The equations of one coordinate of the given rules, as sparse rows.
fn coordinate_system(rules: &[Rule], comp: &[usize], idx: &HashMap<&str, usize>, coord: usize) -> (Vec<Row>, Vec<Frac>) {
    let mut rows = Vec::new();
    let mut rhs = Vec::new();
    for &ri in comp {
        let mut row = Row::new();
        let c = match &rules[ri] {
            Rule::At { x, y, name } => {
                let v = if coord == 0 { *x } else { *y };
                row.insert(idx[name.as_str()], Frac::from_i(1));
                Frac::from_i(v as i128)
            }
            Rule::From { dx, dy, base, name } => {
                let v = if coord == 0 { *dx } else { *dy };
                row.insert(idx[name.as_str()], Frac::from_i(1));
                row.insert(idx[base.as_str()], Frac::from_i(-1));
                Frac::from_i(v as i128)
            }
            Rule::Between { name, a, b } => {
                row.insert(idx[name.as_str()], Frac::from_i(2));
                row.insert(idx[a.as_str()], Frac::from_i(-1));
                row.insert(idx[b.as_str()], Frac::from_i(-1));
                Frac::from_i(0)
            }
        };
        rows.push(row);
        rhs.push(c);
    }
    (rows, rhs)
}

/// Every rule and location in the undirected component containing `target`
/// (two rules are connected when they mention a common location).
fn component(rules: &[Rule], target: &str) -> (Vec<String>, Vec<usize>) {
    let mut by_name: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, r) in rules.iter().enumerate() {
        let mut names = vec![r.name()];
        names.extend(r.deps());
        for nm in names {
            by_name.entry(nm).or_default().push(i);
        }
    }
    let mut seen_names: HashSet<String> = HashSet::from([target.to_string()]);
    let mut seen_rules: HashSet<usize> = HashSet::new();
    let mut queue = vec![target.to_string()];
    while let Some(nm) = queue.pop() {
        for &i in by_name.get(nm.as_str()).unwrap_or_else(|| panic!("{nm} has no rules")) {
            if !seen_rules.insert(i) {
                continue;
            }
            let r = &rules[i];
            let mut names = vec![r.name().to_string()];
            names.extend(r.deps().iter().map(|s| s.to_string()));
            for m in names {
                if seen_names.insert(m.clone()) {
                    queue.push(m);
                }
            }
        }
    }
    let mut names: Vec<String> = seen_names.into_iter().collect();
    names.sort();
    let mut comp: Vec<usize> = seen_rules.into_iter().collect();
    comp.sort();
    (names, comp)
}

/// Solve the instruction system for location `name`'s coordinates.
///
/// The rules of `name`'s component are solved exactly (Gaussian elimination
/// over rationals, x and y separately). The value is reported only when the
/// equations *imply* it — the same in every solution — which is certified
/// two ways: reconstructing a full solution and verifying every original
/// equation against it, and re-running the elimination with the extra
/// equation `name = value` appended (the rank must not grow, proving the
/// value is implied rather than incidental).
fn solve_location(input: &str, name: &str) -> (i64, i64) {
    let rules = parse_input(input);
    let (names, comp) = component(&rules, name);
    let idx: HashMap<&str, usize> = names.iter().enumerate().map(|(i, n)| (n.as_str(), i)).collect();
    let n = names.len();
    let xcol = idx[name];

    let mut result = [None; 2];
    for coord in 0..2 {
        let (rows, rhs) = coordinate_system(&rules, &comp, &idx, coord);
        let (pivot_cols, rrows, rrhs) = rref(rows, rhs, n);
        let rank = pivot_cols.len();

        let pr = pivot_cols
            .iter()
            .position(|&c| c == xcol)
            .unwrap_or_else(|| panic!("{name} coordinate {coord} is not determined by the equations"));
        let free: HashSet<usize> = (0..n).filter(|c| !pivot_cols.contains(c)).collect();
        assert!(
            !rrows[pr].keys().any(|k| free.contains(k)),
            "{name} coordinate {coord} is not uniquely determined"
        );

        // Reconstruct a full solution: free variables 0, pivot i = rrhs[i],
        // and verify every original equation against it.
        let mut value = vec![Frac::from_i(0); n];
        for (i, &pc) in pivot_cols.iter().enumerate() {
            value[pc] = rrhs[i];
        }
        for (ei, &ri) in comp.iter().enumerate() {
            let (lhs, rh) = match &rules[ri] {
                Rule::At { x, y, name: at_name } => {
                    let v = if coord == 0 { *x } else { *y };
                    (value[idx[at_name.as_str()]], Frac::from_i(v as i128))
                }
                Rule::From { dx, dy, base, name: at_name } => {
                    let v = if coord == 0 { *dx } else { *dy };
                    (
                        value[idx[at_name.as_str()]].sub(value[idx[base.as_str()]]),
                        Frac::from_i(v as i128),
                    )
                }
                Rule::Between { name: at_name, a, b } => (
                    value[idx[at_name.as_str()]]
                        .mul(Frac::from_i(2))
                        .sub(value[idx[a.as_str()]])
                        .sub(value[idx[b.as_str()]]),
                    Frac::from_i(0),
                ),
            };
            assert!(lhs == rh, "equation {ei} violated by the reconstructed solution");
        }

        let v = rrhs[pr];
        assert!(v.den == 1, "{name} coordinate {coord} is not a whole number");
        let v = v.num;
        assert!(i64::try_from(v).is_ok(), "{name} coordinate {coord} overflows i64");

        // Certify impliedness: appending the equation `name_coord = v` must
        // not increase the rank.
        let (mut arows, mut arhs) = coordinate_system(&rules, &comp, &idx, coord);
        let mut extra = Row::new();
        extra.insert(xcol, Frac::from_i(1));
        arows.push(extra);
        arhs.push(Frac::from_i(v));
        let (extra_pivots, _, _) = rref(arows, arhs, n);
        assert_eq!(
            extra_pivots.len(),
            rank,
            "{name} coordinate {coord} = {v} is not implied by the equations"
        );

        result[coord] = Some(v);
    }

    (
        i64::try_from(result[0].unwrap()).unwrap(),
        i64::try_from(result[1].unwrap()).unwrap(),
    )
}

/// Part 1: the coordinates of the SHOVEL. Forward/bidirectional constraint
/// propagation is enough for the SHOVEL; the linear solver (used for part 2,
/// and cross-checked against this in the tests) agrees.
fn part1(input: &str) -> (i64, i64) {
    let rules = parse_input(input);
    let mut prop = Propagator { lattice_only: false, pos: Resolved::default() };
    let pos = prop.run(&rules);
    checked_propagated(&rules, &pos, "SHOVEL")
}

/// Part 2: the coordinates of the giant `X`.
fn part2(input: &str) -> (i64, i64) {
    solve_location(input, "X")
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[test]
fn part1_example() {
    let example = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
    assert_eq!(part1(example), (10185, 13797));
    // The linear solver (part 2's method) agrees on the example too.
    assert_eq!(solve_location(example, "SHOVEL"), (10185, 13797));
}

/// The linear solver must agree with forward/bidirectional constraint
/// propagation on the SHOVEL, for both exact rational and lattice-only
/// arithmetic (the input contains distractor `between` rules whose midpoint
/// is not a lattice point).
#[test]
fn real_input_methods_agree_on_shovel() {
    let Ok(input) = std::fs::read_to_string("inputs/day-07a.txt") else {
        eprintln!("skipping: inputs/day-07a.txt not found");
        return;
    };
    let rules = parse_input(&input);
    let mut rational_prop = Propagator { lattice_only: false, pos: Resolved::default() };
    let rational = rational_prop.run(&rules);
    let mut lattice_prop = Propagator { lattice_only: true, pos: Resolved::default() };
    let lattice = lattice_prop.run(&rules);
    let (rx, ry) = rational.get("SHOVEL").expect("SHOVEL resolves rationally");
    let (lx, ly) = lattice.get("SHOVEL").expect("SHOVEL resolves lattice-only");
    assert_eq!(rx.to_int(), lx.to_int(), "SHOVEL x differs between arithmetic modes");
    assert_eq!(ry.to_int(), ly.to_int(), "SHOVEL y differs between arithmetic modes");
    let propagated = checked_propagated(&rules, &rational, "SHOVEL");
    assert_eq!(propagated, part1(&input), "propagation and linear solve disagree on SHOVEL");
}

fn main() {
    let input = read_input("inputs/day-07a.txt");
    let (x, y) = part1(&input);
    println!("Part 1: {x},{y}");
    let (x, y) = part2(&input);
    println!("Part 2: {x},{y}");
}
