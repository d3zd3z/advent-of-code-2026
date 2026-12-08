//! Day 7: Lava Flows
//!
//! The location instructions name 2D locations in three ways: by absolute
//! coordinates, by an offset from another location, or as the exact midpoint
//! of two other locations. Part 1 asks for the coordinates of the `SHOVEL`
//! and part 2 for those of `X`.
//!
//! Every instruction is a linear relation between two or three locations.
//! Part 1 is found by propagation: as soon as all but one of the locations in
//! a relation are known, the last one follows. The document also holds many
//! unrelated instructions whose names are never defined or lead nowhere (like
//! `H` in the example) and which need not put their locations on whole
//! number coordinates, so a location is only accepted when *every* instruction
//! that determines it agrees, midpoints off the lattice are left out, and the
//! result is verified against every instruction afterwards.
//!
//! `X` cannot be found that way: it belongs to a web of midpoints whose
//! endpoints are individually unknown but whose *sums* are tied to located
//! places. Part 2 therefore solves that part of the document as a system of
//! simultaneous linear equations, with exact arithmetic: names linked by
//! offsets share one unknown, and `X is at` / `Z is between` lines become
//! equations. The system turns out consistent, and `X` is pinned down even
//! though 82 other unknowns stay free.

use std::collections::{HashMap, HashSet};

use aoc::read_input;

/// A location as printed in the instructions: `x,y`.
type Pos = (i64, i64);

/// The location part 1 asks about.
const SHOVEL: &str = "SHOVEL";

/// The location part 2 asks about.
const X: &str = "X";

/// One line of the location instructions.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Instruction {
    /// The location the line describes.
    name: String,
    kind: Kind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Kind {
    /// `X is at 123,456`
    At(Pos),
    /// `Y is -2,+8 from X`
    From { other: String, delta: Pos },
    /// `Z is between X and Y`
    Between { a: String, b: String },
}

/// A coordinate pair such as `123,456` or `-2,+8`.
fn pos(text: &str) -> Pos {
    let (x, y) = text
        .split_once(',')
        .unwrap_or_else(|| panic!("malformed coordinates {text:?}"));
    let parse = |t: &str| {
        t.trim()
            .parse::<i64>()
            .unwrap_or_else(|e| panic!("invalid coordinate {t:?}: {e}"))
    };
    (parse(x), parse(y))
}

/// Trims a location name from the instruction text.
fn clean(text: &str) -> String {
    text.trim().to_string()
}

impl Instruction {
    /// Parses one line of the location instructions.
    fn parse(line: &str) -> Self {
        let (name, rest) = line
            .split_once(" is ")
            .unwrap_or_else(|| panic!("malformed instruction {line:?}"));
        let rest = rest.trim();
        let kind = if let Some(coords) = rest.strip_prefix("at ") {
            Kind::At(pos(coords))
        } else if let Some(ends) = rest.strip_prefix("between ") {
            let (a, b) = ends
                .split_once(" and ")
                .unwrap_or_else(|| panic!("malformed instruction {line:?}"));
            Kind::Between {
                a: clean(a),
                b: clean(b),
            }
        } else {
            let (delta, other) = rest
                .split_once(" from ")
                .unwrap_or_else(|| panic!("malformed instruction {line:?}"));
            Kind::From {
                other: clean(other),
                delta: pos(delta),
            }
        };
        Instruction {
            name: clean(name),
            kind,
        }
    }

    /// The locations this instruction relates.
    fn names(&self) -> Vec<&str> {
        match &self.kind {
            Kind::At(_) => vec![&self.name],
            Kind::From { other, .. } => vec![&self.name, other],
            Kind::Between { a, b } => vec![&self.name, a, b],
        }
    }

    /// The locations other than the one being described.
    fn references(&self) -> Vec<&str> {
        match &self.kind {
            Kind::At(_) => Vec::new(),
            Kind::From { other, .. } => vec![other],
            Kind::Between { a, b } => vec![a, b],
        }
    }

    /// The position that follows for a location that is not located yet,
    /// given the locations known so far (`X is at ...` always gives its own
    /// position). `None` if nothing follows because two or more of the
    /// other locations are still unknown, or `Err` if the instruction cannot
    /// hold for whole number coordinates (a midpoint off the lattice).
    fn deduction(&self, known: &HashMap<String, Pos>) -> Result<Option<(&str, Pos)>, ()> {
        let known_at = |n: &str| known.get(n).copied();
        match &self.kind {
            Kind::At(p) => Ok(Some((&self.name, *p))),
            Kind::From { other, delta } => {
                match (known_at(&self.name), known_at(other)) {
                    (Some(_), Some(_)) | (None, None) => Ok(None),
                    (None, Some(q)) => Ok(Some((&self.name, (q.0 + delta.0, q.1 + delta.1)))),
                    (Some(p), None) => Ok(Some((other, (p.0 - delta.0, p.1 - delta.1)))),
                }
            }
            Kind::Between { a, b } => {
                let (x, y, m) = (known_at(a), known_at(b), known_at(&self.name));
                match (x, y, m) {
                    (Some(x), Some(y), _) => {
                        if (x.0 + y.0) % 2 != 0 || (x.1 + y.1) % 2 != 0 {
                            Err(())
                        } else {
                            Ok(Some((&self.name, ((x.0 + y.0) / 2, (x.1 + y.1) / 2))))
                        }
                    }
                    (Some(x), None, Some(m)) => Ok(Some((b, (2 * m.0 - x.0, 2 * m.1 - x.1)))),
                    (None, Some(y), Some(m)) => Ok(Some((a, (2 * m.0 - y.0, 2 * m.1 - y.1)))),
                    _ => Ok(None),
                }
            }
        }
    }

    /// Whether the instruction holds for the given locations; all of the
    /// locations it relates must be known.
    fn holds(&self, known: &HashMap<String, Pos>) -> bool {
        let at = |n: &str| known[n];
        match &self.kind {
            Kind::At(p) => at(&self.name) == *p,
            Kind::From { other, delta } => {
                let (p, q) = (at(&self.name), at(other));
                (p.0 - q.0, p.1 - q.1) == *delta
            }
            Kind::Between { a, b } => {
                let (x, y, m) = (at(a), at(b), at(&self.name));
                (2 * m.0, 2 * m.1) == (x.0 + y.0, x.1 + y.1)
            }
        }
    }

    /// Whether the instruction holds for exact rational positions, which may
    /// lie between lattice points.
    fn holds_exact(&self, at: &dyn Fn(&str) -> RPos) -> bool {
        match &self.kind {
            Kind::At(p) => at(&self.name) == (Frac::from(p.0), Frac::from(p.1)),
            Kind::From { other, delta } => {
                sub(at(&self.name), at(other)) == (Frac::from(delta.0), Frac::from(delta.1))
            }
            Kind::Between { a, b } => {
                let (x, y, m) = (at(a), at(b), at(&self.name));
                add(x, y) == (m.0.mul(2), m.1.mul(2))
            }
        }
    }
}

/// Parses the whole document, skipping blank lines.
fn parse(text: &str) -> Vec<Instruction> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(Instruction::parse)
        .collect()
}

// --- Part 1: propagation ----------------------------------------------------

/// The locations that the instructions pin down on whole number coordinates.
#[derive(Debug, Default)]
struct Locations {
    /// Coordinates by location name.
    known: HashMap<String, Pos>,
    /// Indices of instructions that cannot describe whole number locations
    /// together with the located places: midpoints off the lattice, or
    /// relations contradicted by an accepted location.
    rejected: Vec<usize>,
    /// Names for which two instructions fix different coordinates.
    contested: Vec<String>,
}

impl Locations {
    /// Solves the instructions by propagation.
    ///
    /// The `X is at ...` lines are the starting points. In each pass, every
    /// instruction contributes the position it fixes for a not yet located
    /// name; a name is accepted only if all of these agree. From then on the
    /// location is trusted: an instruction that contradicts it, or whose
    /// midpoint falls off the lattice, is left out from then on. The passes
    /// stop when no new location is accepted.
    fn solve(instructions: &[Instruction]) -> Self {
        let mut locations = Locations::default();
        let (known, rejected, contested) = (&mut locations.known, &mut locations.rejected, &mut locations.contested);
        for inst in instructions {
            if let Kind::At(p) = inst.kind {
                if known.get(&inst.name).is_some_and(|&q| q != p) {
                    // Two lines put the place at different points.
                    known.remove(&inst.name);
                    contested.push(inst.name.clone());
                } else if !contested.contains(&inst.name) {
                    known.insert(inst.name.clone(), p);
                }
            }
        }

        loop {
            let mut proposals: HashMap<&str, Vec<Pos>> = HashMap::new();
            let mut changed = false;
            for (i, inst) in instructions.iter().enumerate() {
                if rejected.contains(&i) {
                    continue;
                }
                if inst.names().iter().all(|n| known.contains_key(*n)) {
                    // Every location it relates is known: it has to agree.
                    if !inst.holds(known) {
                        rejected.push(i);
                    }
                    continue;
                }
                let Ok(deduction) = inst.deduction(known) else {
                    rejected.push(i);
                    continue;
                };
                if let Some((name, p)) = deduction {
                    proposals.entry(name).or_default().push(p);
                }
            }
            for (name, ps) in proposals {
                if ps.iter().all(|&p| p == ps[0]) {
                    known.insert(name.to_string(), ps[0]);
                    changed = true;
                } else if !contested.iter().any(|n| n == name) {
                    contested.push(name.to_string());
                }
            }
            if !changed {
                break;
            }
        }
        locations
    }

    /// The coordinates of `target`, if the instructions pin it down.
    fn get(&self, target: &str) -> Option<Pos> {
        self.known.get(target).copied()
    }

    /// The instructions that relate only located places (so that they can be
    /// checked), whether or not they hold.
    fn determined<'a>(&self, instructions: &'a [Instruction]) -> Vec<(usize, &'a Instruction, bool)> {
        instructions
            .iter()
            .enumerate()
            .filter(|(_, inst)| inst.names().iter().all(|n| self.known.contains_key(*n)))
            .map(|(i, inst)| (i, inst, inst.holds(&self.known)))
            .collect()
    }

    /// The names that `target`'s coordinates depend on, following every
    /// instruction that describes any of them.
    fn dependencies(&self, instructions: &[Instruction], target: &str) -> HashSet<String> {
        let mut seen = HashSet::from([target.to_string()]);
        let mut queue = vec![target.to_string()];
        while let Some(name) = queue.pop() {
            for inst in instructions.iter().filter(|inst| inst.name == name) {
                for r in inst.references() {
                    if seen.insert(r.to_string()) {
                        queue.push(r.to_string());
                    }
                }
            }
        }
        seen
    }

    /// The number of instructions that fix `name` and hold for the located
    /// places: instructions that relate `name` to other located places,
    /// whichever of their names is the one being described.
    fn support(&self, instructions: &[Instruction], name: &str) -> usize {
        instructions
            .iter()
            .filter(|inst| inst.names().contains(&name))
            .filter(|inst| inst.names().iter().all(|n| self.known.contains_key(*n)))
            .filter(|inst| inst.holds(&self.known))
            .count()
    }

    /// Checks that the solution is sound: no name is contested, every
    /// instruction that relates only located places either holds or has been
    /// rejected, and `target` is located and fixed by a holding instruction.
    ///
    /// Panics with a description of the first problem.
    fn check(&self, instructions: &[Instruction], target: &str) {
        assert!(self.known.contains_key(target), "{target} is not pinned down");
        for name in &self.contested {
            panic!("instructions disagree about {name}");
        }
        for (i, inst, holds) in self.determined(instructions) {
            assert!(
                holds || self.rejected.contains(&i),
                "instruction {i} is contradicted by the located places: {inst:?}"
            );
        }
        assert!(self.support(instructions, target) >= 1, "nothing fixes {target}");
    }
}

/// The coordinates of the `SHOVEL`, checked against the whole document.
fn part_one(instructions: &[Instruction]) -> Pos {
    let locations = Locations::solve(instructions);
    let at = locations
        .get(SHOVEL)
        .unwrap_or_else(|| panic!("{SHOVEL} is not pinned down by the instructions"));
    locations.check(instructions, SHOVEL);
    at
}

// --- Part 2: exact linear algebra -------------------------------------------

/// An exact rational number with a positive denominator, for locations that
/// fall between lattice points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Frac {
    num: i128,
    den: i128,
}

impl From<i64> for Frac {
    fn from(n: i64) -> Self {
        Frac {
            num: n as i128,
            den: 1,
        }
    }
}

impl Frac {
    const ZERO: Self = Self { num: 0, den: 1 };

    fn new(num: i128, den: i128) -> Self {
        assert!(den != 0, "zero denominator");
        let g = gcd(num.abs(), den.abs()).max(1);
        let sign = den.signum();
        Self {
            num: num / g * sign,
            den: den / g * sign,
        }
    }

    fn add(self, other: Self) -> Self {
        Self::new(
            self.num * other.den + other.num * self.den,
            self.den * other.den,
        )
    }

    fn neg(self) -> Self {
        Self {
            num: -self.num,
            den: self.den,
        }
    }

    fn sub(self, other: Self) -> Self {
        self.add(other.neg())
    }

    /// Multiplies by an integer.
    fn mul(self, k: i128) -> Self {
        Self::new(self.num * k, self.den)
    }

    /// Divides by a nonzero integer.
    fn div(self, k: i128) -> Self {
        assert!(k != 0, "division by zero");
        Self::new(self.num, self.den * k)
    }

    /// The value as a whole number, if it is one.
    fn integer(self) -> Option<i64> {
        (self.den == 1).then(|| i64::try_from(self.num).ok()).flatten()
    }
}

/// A position with exact rational coordinates.
type RPos = (Frac, Frac);

fn add(a: RPos, b: RPos) -> RPos {
    (a.0.add(b.0), a.1.add(b.1))
}

fn sub(a: RPos, b: RPos) -> RPos {
    (a.0.sub(b.0), a.1.sub(b.1))
}

/// Greatest common divisor of two non-negative numbers.
fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

/// The locations of one connected part of the document, found by solving
/// its instructions as simultaneous linear equations.
struct Relations {
    /// The names in the part, each at `positions[i]`.
    names: Vec<String>,
    /// Positions with every unknown that the equations leave free set to
    /// zero; they satisfy every instruction of the part.
    positions: Vec<RPos>,
    /// Indices of the instructions in the part.
    part: Vec<usize>,
}

impl Relations {
    /// Solves the part of the document that `start` belongs to.
    ///
    /// Names linked by `X is +a,+b from Y` lines differ from `Y` by a fixed
    /// offset, so each such group has a single unknown position and the
    /// `from` lines disappear from the equations. What remains is one
    /// equation per `X is at` line (`position = x,y`) and per `Z is between
    /// X and Y` line (`2z = x + y`), twice: once per coordinate. Integer
    /// elimination brings them to echelon form; the free unknowns are set to
    /// zero and back-substitution gives positions that satisfy every
    /// instruction, which is verified. Returns `Err` if the equations
    /// contradict each other or if `start` is not pinned down.
    fn solve(instructions: &[Instruction], start: &str) -> Result<(Self, RPos), String> {
        // The instructions that mention a name, and the connected part of
        // the document reached from `start` through them.
        let mut by_name: HashMap<&str, Vec<usize>> = HashMap::new();
        for (i, inst) in instructions.iter().enumerate() {
            for n in inst.names() {
                by_name.entry(n).or_default().push(i);
            }
        }
        let mut names = vec![start.to_string()];
        let mut index: HashMap<&str, usize> = HashMap::from([(start, 0)]);
        let mut seen = vec![false; instructions.len()];
        let mut part = Vec::new();
        let mut queue = vec![0];
        while let Some(i) = queue.pop() {
            for &idx in by_name.get(names[i].as_str()).into_iter().flatten() {
                if seen[idx] {
                    continue;
                }
                seen[idx] = true;
                part.push(idx);
                for n in instructions[idx].names() {
                    if !index.contains_key(n) {
                        index.insert(n, names.len());
                        names.push(n.to_string());
                        queue.push(names.len() - 1);
                    }
                }
            }
        }
        let at = |n: &str| index[n];

        // Groups of names that differ only by offsets: union-find over the
        // `from` lines, then each name's offset from its group.
        let mut parent: Vec<usize> = (0..names.len()).collect();
        fn find(parent: &mut [usize], i: usize) -> usize {
            if parent[i] != i {
                parent[i] = find(parent, parent[i]);
            }
            parent[i]
        }
        // `links[o]` holds `(n, d)` when `n` is `d` from `o`.
        let mut links: HashMap<usize, Vec<(usize, Pos)>> = HashMap::new();
        for &idx in &part {
            if let Kind::From { other, delta } = &instructions[idx].kind {
                let (n, o) = (at(&instructions[idx].name), at(other));
                let (root_n, root_o) = (find(&mut parent, n), find(&mut parent, o));
                parent[root_o] = root_n;
                links.entry(o).or_default().push((n, *delta));
                links.entry(n).or_default().push((o, (-delta.0, -delta.1)));
            }
        }
        let mut group_of: Vec<Option<usize>> = vec![None; names.len()];
        let mut groups = 0;
        for i in 0..names.len() {
            if find(&mut parent, i) == i {
                group_of[i] = Some(groups);
                groups += 1;
            }
        }
        let group_of: Vec<usize> = (0..names.len())
            .map(|i| group_of[find(&mut parent, i)].expect("every group has a representative"))
            .collect();
        // Offsets from each group's first name, by following the links.
        let mut first_of_group: Vec<Option<usize>> = vec![None; groups];
        for i in 0..names.len() {
            if first_of_group[group_of[i]].is_none() {
                first_of_group[group_of[i]] = Some(i);
            }
        }
        let mut offsets: Vec<Option<Pos>> = vec![None; names.len()];
        for r in first_of_group.iter().flatten().copied() {
            offsets[r] = Some((0, 0));
            let mut stack = vec![r];
            while let Some(i) = stack.pop() {
                let base = offsets[i].expect("reached from the first name of its group");
                for &(j, d) in links.get(&i).into_iter().flatten() {
                    let p = (base.0 + d.0, base.1 + d.1);
                    match offsets[j] {
                        Some(q) if q != p => {
                            return Err(format!(
                                "instructions put {} at two different offsets within its group",
                                names[j]
                            ))
                        }
                        None => {
                            offsets[j] = Some(p);
                            stack.push(j);
                        }
                        _ => {}
                    }
                }
            }
        }
        let offsets: Vec<Pos> = offsets
            .into_iter()
            .collect::<Option<_>>()
            .expect("every name belongs to a group");

        // One equation per `at` or `between` line, as an integer row over
        // the group positions, with the x and y right-hand sides appended.
        let width = groups;
        let mut rows: Vec<Vec<i128>> = Vec::new();
        for &idx in &part {
            let inst = &instructions[idx];
            let mut row = vec![0i128; width + 2];
            match &inst.kind {
                Kind::At(p) => {
                    let (g, o) = (group_of[at(&inst.name)], offsets[at(&inst.name)]);
                    row[g] = 1;
                    row[width] = (p.0 - o.0) as i128;
                    row[width + 1] = (p.1 - o.1) as i128;
                }
                Kind::From { .. } => continue,
                Kind::Between { a, b } => {
                    for (name, k) in [(inst.name.as_str(), 2i128), (a.as_str(), -1), (b.as_str(), -1)] {
                        let i = at(name);
                        row[group_of[i]] += k;
                        row[width] -= k * offsets[i].0 as i128;
                        row[width + 1] -= k * offsets[i].1 as i128;
                    }
                }
            }
            rows.push(row);
        }

        // Echelon form. Each step combines two rows as `pivot * row - f *
        // pivot row`, which keeps everything integer, and divides the row
        // by the gcd of its entries to keep the numbers small.
        let mut pivots: Vec<(usize, usize)> = Vec::new();
        for col in 0..width {
            let Some(p) = (pivots.len()..rows.len()).find(|&r| rows[r][col] != 0) else {
                continue;
            };
            let r = pivots.len();
            rows.swap(r, p);
            for i in r + 1..rows.len() {
                if rows[i][col] == 0 {
                    continue;
                }
                let (piv, f) = (rows[r][col], rows[i][col]);
                let mut g: i128 = 0;
                for j in col..rows[i].len() {
                    let v = rows[i][j]
                        .checked_mul(piv)
                        .and_then(|v| f.checked_mul(rows[r][j]).and_then(|w| v.checked_sub(w)))
                        .expect("equation coefficients too large");
                    rows[i][j] = v;
                    g = gcd(g, v.abs());
                }
                if g > 1 {
                    for v in &mut rows[i] {
                        *v /= g;
                    }
                }
            }
            pivots.push((r, col));
        }
        // Rows without a pivot must have vanishing right-hand sides.
        for row in &rows[pivots.len()..] {
            if row[width] != 0 || row[width + 1] != 0 {
                return Err("the instructions contradict each other".into());
            }
        }

        // Positions with the free unknowns set to zero, by back-substitution.
        let mut unknowns: Vec<RPos> = vec![(Frac::ZERO, Frac::ZERO); width];
        for &(r, c) in pivots.iter().rev() {
            let (mut x, mut y) = (Frac::new(rows[r][width], 1), Frac::new(rows[r][width + 1], 1));
            for j in c + 1..width {
                if rows[r][j] != 0 {
                    x = x.sub(unknowns[j].0.mul(rows[r][j]));
                    y = y.sub(unknowns[j].1.mul(rows[r][j]));
                }
            }
            unknowns[c] = (x.div(rows[r][c]), y.div(rows[r][c]));
        }
        let positions: Vec<RPos> = (0..names.len())
            .map(|i| add(unknowns[group_of[i]], (Frac::from(offsets[i].0), Frac::from(offsets[i].1))))
            .collect();
        // Every instruction of the part must hold for these positions.
        let lookup = |n: &str| positions[at(n)];
        for &idx in &part {
            if !instructions[idx].holds_exact(&lookup) {
                return Err(format!("instruction {idx} does not hold: {:?}", instructions[idx]));
            }
        }

        // `start` is pinned down exactly when its row in reduced echelon
        // form mentions no other unknown: reduce its row by the later pivot
        // rows and see.
        let target = group_of[0];
        let Some(t) = pivots.iter().position(|&(_, c)| c == target) else {
            return Err(format!("{start} is not pinned down by the instructions"));
        };
        let mut row = rows[pivots[t].0].clone();
        for &(pr, pc) in &pivots[t + 1..] {
            if row[pc] == 0 {
                continue;
            }
            let (piv, f) = (rows[pr][pc], row[pc]);
            for j in 0..row.len() {
                row[j] = row[j]
                    .checked_mul(piv)
                    .and_then(|v| f.checked_mul(rows[pr][j]).and_then(|w| v.checked_sub(w)))
                    .expect("equation coefficients too large");
            }
            let g = row.iter().filter(|&&v| v != 0).fold(0, |g, v| gcd(g, v.abs()));
            if g > 1 {
                for v in &mut row {
                    *v /= g;
                }
            }
        }
        if (0..width).filter(|&j| j != target).any(|j| row[j] != 0) {
            return Err(format!("{start} is not pinned down: it depends on other unknowns"));
        }
        let c = row[target];
        let value = add(
            (Frac::new(row[width], c), Frac::new(row[width + 1], c)),
            (Frac::from(offsets[0].0), Frac::from(offsets[0].1)),
        );
        if positions[0] != value {
            return Err(format!("{start} has different positions in two solutions"));
        }
        Ok((Relations { names, positions, part }, value))
    }

    /// The position of `name` in the solved part, if it belongs to it.
    fn position(&self, name: &str) -> Option<RPos> {
        self.names.iter().position(|n| n == name).map(|i| self.positions[i])
    }
}

/// The coordinates of `X`, from the simultaneous solution of its part of the
/// document, together with that solution.
fn part_two(instructions: &[Instruction]) -> (Relations, Pos) {
    let (relations, at) = Relations::solve(instructions, X).unwrap_or_else(|e| panic!("cannot locate {X}: {e}"));
    let (x, y) = (at.0.integer(), at.1.integer());
    match (x, y) {
        (Some(x), Some(y)) => (relations, (x, y)),
        _ => panic!("{X} is not on whole number coordinates: {at:?}"),
    }
}

fn main() {
    let input = read_input("inputs/day-07a.txt");
    let instructions = parse(&input);
    let locations = Locations::solve(&instructions);
    let holds = locations
        .determined(&instructions)
        .into_iter()
        .filter(|&(_, _, holds)| holds)
        .count();
    println!(
        "{} instructions: {} locations resolved; {} instructions hold, {} are rejected, {} are unresolved",
        instructions.len(),
        locations.known.len(),
        holds,
        locations.rejected.len(),
        instructions.len() - holds - locations.rejected.len(),
    );
    let dependencies = locations.dependencies(&instructions, SHOVEL);
    let least_support = dependencies
        .iter()
        .filter(|name| name.as_str() != SHOVEL)
        .map(|name| locations.support(&instructions, name))
        .min()
        .unwrap_or(0);
    println!(
        "{SHOVEL} depends on {} other places, each fixed by at least {least_support} instructions",
        dependencies.len() - 1
    );
    let (x, y) = part_one(&instructions);
    println!("part 1: {x},{y}");

    let (relations, (x, y)) = part_two(&instructions);
    let off_lattice = relations
        .positions
        .iter()
        .filter(|p| p.0.integer().is_none() || p.1.integer().is_none())
        .count();
    println!(
        "{X} belongs to a part of the document with {} names and {} instructions, satisfied by one solution; {off_lattice} names lie between whole number coordinates",
        relations.names.len(),
        relations.part.len()
    );
    if let Some(Kind::From { other, delta }) = instructions.iter().find(|i| i.name == X).map(|i| &i.kind) {
        if let Some((qx, qy)) = relations.position(other).map(|q| (q.0.integer().unwrap(), q.1.integer().unwrap())) {
            println!("{X} is {delta:?} from {other} at {qx},{qy}");
        }
    }
    println!("part 2: {x},{y}");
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

    /// Part 2 needs simultaneous equations: every midpoint has an unknown
    /// endpoint, so no single instruction determines anything, yet the three
    /// midpoints together with the anchors pin every place down.
    const EXAMPLE_X: &str = "\
A is at 0,0
B is at 100,40
T is at 40,20
U is between A and V
W is between B and V
T is between U and W
X is +5,+5 from W
";

    #[test]
    fn example_instructions_parse() {
        let instructions = parse(EXAMPLE);
        assert_eq!(instructions.len(), 8);
        assert_eq!(
            instructions[1],
            Instruction {
                name: "B".into(),
                kind: Kind::From {
                    other: "A".into(),
                    delta: (17, -161)
                }
            }
        );
        assert_eq!(
            instructions[5],
            Instruction {
                name: "SHOVEL".into(),
                kind: Kind::Between {
                    a: "F".into(),
                    b: "C".into()
                }
            }
        );
    }

    #[test]
    fn example_part_one_is_10185_13797() {
        let instructions = parse(EXAMPLE);
        let locations = Locations::solve(&instructions);
        // The worked example, step by step.
        assert_eq!(locations.get("B"), Some((10623, 13546)));
        assert_eq!(locations.get("D"), Some((10501, 13717)));
        assert_eq!(locations.get("C"), Some((10410, 13777)));
        assert_eq!(locations.get("SHOVEL"), Some((10185, 13797)));
        // `H` is never located, so `G` stays unknown.
        assert_eq!(locations.get("G"), None);
        assert_eq!(locations.get("H"), None);
        assert_eq!(part_one(&instructions), (10185, 13797));
    }

    #[test]
    fn between_works_in_every_direction() {
        // A known midpoint locates either endpoint, and an offset may be read
        // backwards to locate the location it is measured from.
        let text = "\
Z is between X and Y
X is at 10,20
Z is at 13,25
W is +2,+2 from V
W is at 7,9
";
        let locations = Locations::solve(&parse(text));
        assert_eq!(locations.get("Y"), Some((16, 30)));
        assert_eq!(locations.get("V"), Some((5, 7)));
    }

    #[test]
    fn redundant_instructions_agree() {
        // The same location described twice (once as an anchor of another
        // location) is fine as long as both agree.
        let text = "\
A is at 100,100
B is +10,+0 from A
C is +20,+0 from A
M is between A and C
M is +0,+0 from B
N is +4,+4 from M
";
        let instructions = parse(&text);
        let locations = Locations::solve(&instructions);
        assert_eq!(locations.get("M"), Some((110, 100)));
        assert_eq!(locations.get("N"), Some((114, 104)));
        assert!(locations.rejected.is_empty());
        assert!(locations.determined(&instructions).into_iter().all(|(_, _, holds)| holds));
        // `M` is fixed by its midpoint, by its offset from `B` and by the
        // offset of `N` from it.
        assert_eq!(locations.support(&instructions, "M"), 3);
    }

    #[test]
    fn false_leads_are_rejected() {
        // A midpoint off the lattice and a description that contradicts a
        // located place are both rejected; nothing else is disturbed.
        let text = "\
X is at 1,2
Y is at 2,2
Z is between X and Y
W is +5,+5 from X
P is +1,+1 from X
W is +6,+5 from P
V is +4,+2 from X
T is between X and V
";
        let instructions = parse(&text);
        let locations = Locations::solve(&instructions);
        assert_eq!(locations.get("Z"), None);
        assert_eq!(locations.get("W"), Some((6, 7)));
        assert_eq!(locations.get("V"), Some((5, 4)));
        assert_eq!(locations.get("T"), Some((3, 3)));
        assert_eq!(locations.rejected, [2, 5]);
        locations.check(&instructions, "T");
    }

    #[test]
    fn disagreeing_instructions_leave_a_name_unlocated() {
        // Neither of two instructions that fix a place differently is
        // preferred; the name is left out and reported.
        let text = "\
Q is at 0,0
R is +1,+0 from Q
R is +2,+0 from Q
S is +1,+1 from R
T is at 5,5
T is at 6,5
";
        let instructions = parse(&text);
        let locations = Locations::solve(&instructions);
        assert_eq!(locations.get("R"), None);
        assert_eq!(locations.get("S"), None);
        // Two `at` lines that disagree are no better.
        assert_eq!(locations.get("T"), None);
        let mut contested = locations.contested.clone();
        contested.sort();
        assert_eq!(contested, ["R", "T"]);
        assert!(locations.rejected.is_empty());
    }

    #[test]
    fn example_part_two_needs_simultaneous_equations() {
        let instructions = parse(EXAMPLE_X);
        // Nothing can be deduced one step at a time.
        let locations = Locations::solve(&instructions);
        assert_eq!(locations.get("U"), None);
        assert_eq!(locations.get("W"), None);
        assert_eq!(locations.get("V"), None);
        assert_eq!(locations.get("X"), None);
        // Solving the relations together does: 2U = A + V, 2W = B + V and
        // 2T = U + W.
        let (relations, x) = Relations::solve(&instructions, "X").expect("X is pinned down");
        let int = |p: RPos| (p.0.integer(), p.1.integer());
        assert_eq!(int(relations.position("U").unwrap()), (Some(15), Some(10)));
        assert_eq!(int(relations.position("V").unwrap()), (Some(30), Some(20)));
        assert_eq!(int(relations.position("W").unwrap()), (Some(65), Some(30)));
        assert_eq!(int(x), (Some(70), Some(35)));
        // A name left free by the equations is reported as not pinned down.
        // (`H` is not even mentioned.)
        assert!(Relations::solve(&instructions, "H").is_err());
    }

    #[test]
    fn example_part_two_agrees_with_part_one() {
        // The puzzle's part 1 example, solved as a system of equations.
        let instructions = parse(EXAMPLE);
        let (_, at) = Relations::solve(&instructions, "SHOVEL").expect("SHOVEL is pinned down");
        assert_eq!((at.0.integer(), at.1.integer()), (Some(10185), Some(13797)));
    }

    #[test]
    fn rational_points_between_lattice_points() {
        // A midpoint of two lattice points that is not itself on the
        // lattice is a valid exact position; part 1 leaves it out.
        let text = "\
X is at 1,2
Y is at 2,2
Z is between X and Y
W is +1,+0 from Z
";
        let instructions = parse(&text);
        let (relations, _) = Relations::solve(&instructions, "X").expect("X is pinned down");
        assert_eq!(relations.position("Z"), Some((Frac::new(3, 2), Frac::from(2))));
        assert_eq!(relations.position("W"), Some((Frac::new(5, 2), Frac::from(2))));
        assert_eq!(Locations::solve(&instructions).get("Z"), None);
    }

    /// Every position that following the descriptions of `name` recursively
    /// can lead to, independently of the propagation in [`Locations::solve`].
    /// Descriptions that end in a name without a position, or in a cycle, or
    /// that put a midpoint off the lattice, or that lead nowhere.
    fn follow(
        name: &str,
        instructions: &[Instruction],
        cache: &mut HashMap<String, Vec<Pos>>,
        stack: &mut HashSet<String>,
        cycles: &mut usize,
    ) -> Vec<Pos> {
        if !stack.insert(name.to_string()) {
            *cycles += 1;
            return Vec::new();
        }
        if let Some(values) = cache.get(name) {
            stack.remove(name);
            return values.clone();
        }
        let cycles_before = *cycles;
        let mut values = Vec::new();
        for inst in instructions.iter().filter(|inst| inst.name == name) {
            match &inst.kind {
                Kind::At(p) => values.push(*p),
                Kind::From { other, delta } => {
                    values.extend(
                        follow(other, instructions, cache, stack, cycles)
                            .into_iter()
                            .map(|q| (q.0 + delta.0, q.1 + delta.1)),
                    );
                }
                Kind::Between { a, b } => {
                    for x in follow(a, instructions, cache, stack, cycles) {
                        for y in follow(b, instructions, cache, stack, cycles) {
                            if (x.0 + y.0) % 2 == 0 && (x.1 + y.1) % 2 == 0 {
                                values.push(((x.0 + y.0) / 2, (x.1 + y.1) / 2));
                            }
                        }
                    }
                }
            }
        }
        stack.remove(name);
        // While a cycle is being unwound the answers are incomplete, so
        // only answers found without meeting a cycle are cached.
        if *cycles == cycles_before {
            cache.insert(name.to_string(), values.clone());
        }
        values
    }

    #[test]
    fn following_the_descriptions_from_the_shovel_agrees() {
        let instructions = parse(&read_input("inputs/day-07a.txt"));
        let values: HashSet<Pos> = follow(SHOVEL, &instructions, &mut HashMap::new(), &mut HashSet::new(), &mut 0)
            .into_iter()
            .collect();
        assert_eq!(values, HashSet::from([(13156, 13841)]));
        assert_eq!(values.into_iter().next(), Some(part_one(&instructions)));
    }

    #[test]
    fn real_input_is_consistent_and_the_shovel_is_well_supported() {
        let instructions = parse(&read_input("inputs/day-07a.txt"));
        let locations = Locations::solve(&instructions);
        // No name is fixed at two different points by different instructions.
        assert!(locations.contested.is_empty(), "{:?}", locations.contested);
        // Exactly one instruction cannot hold for whole number coordinates:
        // a midpoint of two `at` places that falls off the lattice.
        // Everything else that can be checked does hold.
        assert_eq!(locations.rejected, [243]);
        assert_eq!(instructions[243].name, "QNMVM");
        locations.check(&instructions, SHOVEL);
        // The SHOVEL and every place it depends on is pinned down, each by
        // at least two agreeing instructions (the SHOVEL by its single one).
        for name in locations.dependencies(&instructions, SHOVEL) {
            let support = locations.support(&instructions, &name);
            let needed = usize::from(name != SHOVEL) + 1;
            assert!(support >= needed, "{name} is only fixed by {support} instruction(s)");
        }
        let at = part_one(&instructions);
        assert_eq!(at, (13156, 13841));
        // The answer is the midpoint of the two places its instruction names.
        let shovel = instructions.iter().find(|i| i.name == SHOVEL).unwrap();
        let Kind::Between { a, b } = &shovel.kind else { panic!("unexpected SHOVEL instruction") };
        let (pa, pb) = (locations.get(a).unwrap(), locations.get(b).unwrap());
        assert_eq!(at, ((pa.0 + pb.0) / 2, (pa.1 + pb.1) / 2));
        // Solving the SHOVEL's part of the document as equations agrees.
        let (_, solved) = Relations::solve(&instructions, SHOVEL).expect("SHOVEL is pinned down");
        assert_eq!((solved.0.integer(), solved.1.integer()), (Some(13156), Some(13841)));
    }

    #[test]
    fn real_input_part_two_is_well_determined() {
        let instructions = parse(&read_input("inputs/day-07a.txt"));
        let locations = Locations::solve(&instructions);
        let (relations, x) = Relations::solve(&instructions, X).expect("X is pinned down");
        // X is outside the part of the document that the SHOVEL belongs to.
        assert!(relations.position(SHOVEL).is_none());
        assert_eq!(part_two(&instructions).1, (18726, 13976));
        assert_eq!((x.0.integer(), x.1.integer()), (Some(18726), Some(13976)));
        // Every place that propagation located in X's part agrees with the
        // simultaneous solution.
        let mut agreed = 0;
        for (i, name) in relations.names.iter().enumerate() {
            if let Some(p) = locations.get(name) {
                assert_eq!(relations.positions[i], (Frac::from(p.0), Frac::from(p.1)), "{name}");
                agreed += 1;
            }
        }
        assert_eq!(agreed, 183);
        // The answer agrees with the one relation that describes X.
        let inst = instructions.iter().find(|i| i.name == X).unwrap();
        let Kind::From { other, delta } = &inst.kind else { panic!("unexpected X instruction") };
        let q = relations.position(other).unwrap();
        assert_eq!(add(q, (Frac::from(delta.0), Frac::from(delta.1))), x);
    }
}
