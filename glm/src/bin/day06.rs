//! Day 6: Obscured Airfield
//!
//! The instruction manual lists, for every light, the lights it is wired to.
//! The wires form a large square grid, but the IDs are scrambled, so the
//! shape has to be unfolded from the graph. Part 1 asks for the ID of the
//! light exactly in the middle of the grid. Part 2 then rotates, flips and
//! shifts the grid so that lights 1, 2 and 3 land on given coordinates, and
//! asks for the coordinates of light 2026.

use std::collections::{HashMap, HashSet, VecDeque};

use aoc::read_input;

/// A light ID as printed in the manual.
type Id = u32;

/// A position in the grid (column, row), counted from the corner where the
/// unfolding starts. Also used for coordinates as printed in the puzzle.
type Pos = (i64, i64);

/// Where lights 1, 2 and 3 must be put to orient the grid correctly.
const ANCHORS: [(Id, Pos); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

/// The light whose coordinates part 2 asks for.
const TARGET: Id = 2026;

fn add(a: Pos, b: Pos) -> Pos {
    (a.0 + b.0, a.1 + b.1)
}

fn sub(a: Pos, b: Pos) -> Pos {
    (a.0 - b.0, a.1 - b.1)
}

fn manhattan(a: Pos, b: Pos) -> usize {
    let (dx, dy) = sub(a, b);
    (dx.unsigned_abs() + dy.unsigned_abs()) as usize
}

/// The wire graph. Nodes are compact indices; `ids` maps them back to the IDs
/// printed in the manual.
#[derive(Debug, Clone)]
struct Lights {
    ids: Vec<Id>,
    /// Sorted, deduplicated adjacency lists.
    adj: Vec<Vec<usize>>,
}

impl Lights {
    /// Parses a manual with one line such as `5-7,6,2` per light. Connections
    /// are not directional, so a wire listed from both ends is kept once.
    fn parse(text: &str) -> Self {
        fn node(text: &str, ids: &mut Vec<Id>, index: &mut HashMap<Id, usize>) -> usize {
            let id: Id = text
                .parse()
                .unwrap_or_else(|e| panic!("invalid light ID {text:?}: {e}"));
            if let Some(&i) = index.get(&id) {
                i
            } else {
                ids.push(id);
                index.insert(id, ids.len() - 1);
                ids.len() - 1
            }
        }

        let mut ids: Vec<Id> = Vec::new();
        let mut index: HashMap<Id, usize> = HashMap::new();
        let mut edges: HashSet<(usize, usize)> = HashSet::new();

        for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let (from, to) = line
                .split_once('-')
                .unwrap_or_else(|| panic!("malformed manual line {line:?}"));
            let a = node(from, &mut ids, &mut index);
            for other in to.split(',') {
                let b = node(other.trim(), &mut ids, &mut index);
                if a != b {
                    edges.insert(if a < b { (a, b) } else { (b, a) });
                }
            }
        }

        let mut adj = vec![Vec::new(); ids.len()];
        for &(a, b) in &edges {
            adj[a].push(b);
            adj[b].push(a);
        }
        for list in &mut adj {
            list.sort_unstable();
        }
        Lights { ids, adj }
    }

    fn len(&self) -> usize {
        self.ids.len()
    }

    /// The node index of a light ID, if the manual mentions it.
    fn index_of(&self, id: Id) -> Option<usize> {
        self.ids.iter().position(|&other| other == id)
    }

    /// Shortest-path distances (in wires) from one light to every light.
    fn distances(&self, from: usize) -> Vec<usize> {
        let mut dist = vec![usize::MAX; self.len()];
        let mut queue = VecDeque::new();
        dist[from] = 0;
        queue.push_back(from);
        while let Some(v) = queue.pop_front() {
            for &w in &self.adj[v] {
                if dist[w] == usize::MAX {
                    dist[w] = dist[v] + 1;
                    queue.push_back(w);
                }
            }
        }
        dist
    }

    /// The distance in wires between two lights.
    fn distance(&self, a: Id, b: Id) -> usize {
        let (a, b) = (
            self.index_of(a).expect("light is in the manual"),
            self.index_of(b).expect("light is in the manual"),
        );
        self.distances(a)[b]
    }

    /// The graph-theoretic centre: the light that minimises the distance to
    /// the farthest light. For a square grid with an odd side that is exactly
    /// the middle light.
    fn centre(&self) -> usize {
        (0..self.len())
            .map(|v| {
                let eccentricity = self.distances(v).into_iter().max().unwrap_or(0);
                (eccentricity, v)
            })
            .min()
            .map(|(_, v)| v)
            .expect("no lights")
    }
}

/// The four orthogonally adjacent positions of `p`.
fn around(p: Pos) -> [Pos; 4] {
    let (x, y) = p;
    [(x, y + 1), (x, y - 1), (x + 1, y), (x - 1, y)]
}

/// Whether two positions are orthogonally adjacent.
fn adjacent(a: Pos, b: Pos) -> bool {
    manhattan(a, b) == 1
}

/// The eight ways a square grid can be rotated and flipped about the origin:
/// four rotations followed by their mirror images.
fn isometries((x, y): Pos) -> [Pos; 8] {
    [
        (x, y),
        (-y, x),
        (-x, -y),
        (y, -x),
        (-x, y),
        (x, -y),
        (y, x),
        (-y, -x),
    ]
}

/// Whether the unplaced light `u`, reached from the light at `from`, can sit
/// at `p`: every already-placed light wired to `u` must be adjacent to `p`,
/// and every placed light adjacent to `p` must be wired to `u`.
fn fits(lights: &Lights, pos: &[Option<Pos>], at: &HashMap<Pos, usize>, u: usize, p: Pos, from: Pos) -> bool {
    let wired_to_u = |w: usize| lights.adj[u].contains(&w);
    lights.adj[u]
        .iter()
        .filter_map(|&w| pos[w])
        .all(|q| q == from || adjacent(q, p))
        && around(p)
            .into_iter()
            .filter(|&q| q != from)
            .all(|q| at.get(&q).is_none_or(|&w| wired_to_u(w)))
}

/// Puts light `v` on cell `p` and queues it for the unfolding.
fn place(
    v: usize,
    p: Pos,
    pos: &mut [Option<Pos>],
    at: &mut HashMap<Pos, usize>,
    queue: &mut VecDeque<usize>,
) {
    pos[v] = Some(p);
    at.insert(p, v);
    queue.push_back(v);
}

/// The grid of lights recovered from the wire graph.
#[derive(Debug)]
struct Grid {
    /// Side length.
    n: usize,
    /// `cells[row][col]` is the light at that position.
    cells: Vec<Vec<usize>>,
    /// `pos[v]` is the cell of light `v`; valid once [`Grid::check`] passes.
    pos: Vec<Pos>,
}

impl Grid {
    /// Unfolds the wire graph into a square grid.
    ///
    /// Starting from a corner (the light with the fewest wires), lights are
    /// placed outward in breadth-first order. When the light `v` at `(x, y)`
    /// is processed, the cells `(x-1, y)` and `(x, y-1)` are already placed,
    /// so each unplaced neighbour of `v` must sit at `(x, y+1)` or `(x+1, y)`.
    /// A neighbour matches a cell when all of its other wires, and all of the
    /// cell's other neighbours, agree; a cell with no matching neighbour lies
    /// outside the grid.
    fn unfold(lights: &Lights) -> Grid {
        let corner = (0..lights.len())
            .min_by_key(|&v| (lights.adj[v].len(), v))
            .expect("no lights");

        let mut pos: Vec<Option<Pos>> = vec![None; lights.len()];
        let mut at: HashMap<Pos, usize> = HashMap::new();
        let mut queue: VecDeque<usize> = VecDeque::new();

        place(corner, (0, 0), &mut pos, &mut at, &mut queue);
        // The corner's two neighbours fix the two axes. Either assignment is a
        // valid unfolding (they differ by a reflection); the first neighbour
        // takes `(0, 1)` so that each diagonal is visited in increasing column
        // order, which is what makes the `fits` checks unambiguous.
        let mut axes = [(0, 1), (1, 0)].into_iter();
        for &u in &lights.adj[corner] {
            let p = axes.next().expect("a corner has at most two wires");
            place(u, p, &mut pos, &mut at, &mut queue);
        }

        while let Some(v) = queue.pop_front() {
            let (x, y) = pos[v].expect("queued light is placed");
            for p in [(x, y + 1), (x + 1, y)] {
                if at.contains_key(&p) {
                    continue;
                }
                let matches: Vec<usize> = lights.adj[v]
                    .iter()
                    .copied()
                    .filter(|&u| pos[u].is_none() && fits(lights, &pos, &at, u, p, (x, y)))
                    .collect();
                match matches[..] {
                    [u] => place(u, p, &mut pos, &mut at, &mut queue),
                    // No unplaced neighbour fits: the cell is off the grid.
                    [] => {}
                    _ => panic!("cannot unfold: several lights fit the cell {p:?}"),
                }
            }
        }

        let n = at.keys().map(|&(x, y)| x.max(y)).max().unwrap_or(0) as usize + 1;
        let mut cells = vec![vec![usize::MAX; n]; n];
        let mut placed = vec![(-1, -1); lights.len()];
        for (&(x, y), &v) in &at {
            cells[y as usize][x as usize] = v;
            placed[v] = (x, y);
        }
        Grid {
            n,
            cells,
            pos: placed,
        }
    }

    /// Checks that the unfolding is a complete square grid whose wires are
    /// exactly those of the manual.
    fn check(&self, lights: &Lights) -> Result<(), String> {
        if self.cells.iter().flatten().any(|&v| v == usize::MAX) {
            return Err("the grid has empty cells".into());
        }
        if self.n * self.n != lights.len() {
            return Err(format!(
                "the grid holds {} lights but the manual describes {}",
                self.n * self.n,
                lights.len()
            ));
        }
        let mut wires = 0;
        for row in 0..self.n {
            for col in 0..self.n {
                let a = self.cells[row][col];
                for (dc, dr) in [(1, 0), (0, 1)] {
                    if let (Some(nc), Some(nr)) = (
                        (col + dc < self.n).then_some(col + dc),
                        (row + dr < self.n).then_some(row + dr),
                    ) {
                        let b = self.cells[nr][nc];
                        if !lights.adj[a].contains(&b) {
                            return Err(format!("cells ({row},{col}) and ({nr},{nc}) are not wired"));
                        }
                        wires += 1;
                    }
                }
            }
        }
        let total: usize = lights.adj.iter().map(Vec::len).sum();
        if total != 2 * wires {
            return Err(format!("the manual lists {} wires but the grid has {wires}", total / 2));
        }
        Ok(())
    }

    /// The light in the exact middle of the grid, if the side is odd.
    fn middle(&self) -> Option<usize> {
        (self.n % 2 == 1).then(|| {
            let m = self.n / 2;
            self.cells[m][m]
        })
    }

    /// Every way of orienting the grid that puts each anchor light on its
    /// given coordinates: an index into [`isometries`] plus a shift.
    fn orientations(&self, lights: &Lights, anchors: &[(Id, Pos); 3]) -> Vec<(usize, Pos)> {
        let images: Vec<[Pos; 8]> = anchors
            .iter()
            .map(|&(id, _)| {
                let v = lights
                    .index_of(id)
                    .unwrap_or_else(|| panic!("light {id} is not in the manual"));
                isometries(self.pos[v])
            })
            .collect();
        (0..8)
            .filter_map(|k| {
                let shift = sub(anchors[0].1, images[0][k]);
                let aligned = [1, 2]
                    .iter()
                    .all(|&i| add(images[i][k], shift) == anchors[i].1);
                aligned.then_some((k, shift))
            })
            .collect()
    }

    /// The coordinates of any light (by node index) after the grid has been
    /// rotated, flipped and shifted so that the anchor lights sit on their
    /// given coordinates.
    fn oriented(&self, lights: &Lights, anchors: &[(Id, Pos); 3]) -> impl Fn(usize) -> Pos + '_ {
        let (k, shift) = self
            .orientations(lights, anchors)
            .first()
            .copied()
            .expect("no rotation or flip puts the anchor lights on their coordinates");
        move |v| add(isometries(self.pos[v])[k], shift)
    }
}

/// Unfolds the manual into a checked grid, panicking if it is not a square grid.
fn unfold_checked(text: &str) -> (Lights, Grid) {
    let lights = Lights::parse(text);
    let grid = Grid::unfold(&lights);
    if let Err(e) = grid.check(&lights) {
        panic!("unfolding failed: {e}");
    }
    (lights, grid)
}

/// The ID of the light in the middle of the grid.
fn part_one(lights: &Lights, grid: &Grid) -> Id {
    let middle = grid.middle().expect("the grid has no single middle light");
    lights.ids[middle]
}

/// The coordinates of `target` once the grid is oriented by the anchor lights.
fn part_two(lights: &Lights, grid: &Grid, anchors: &[(Id, Pos); 3], target: Id) -> Pos {
    let v = lights
        .index_of(target)
        .unwrap_or_else(|| panic!("light {target} is not in the manual"));
    grid.oriented(lights, anchors)(v)
}

fn main() {
    let input = read_input("inputs/day-06a.txt");
    let (lights, grid) = unfold_checked(&input);
    println!("grid: {} x {}", grid.n, grid.n);
    println!("centre by eccentricity: {}", lights.ids[lights.centre()]);
    println!("part 1: {}", part_one(&lights, &grid));
    let orientations = grid.orientations(&lights, &ANCHORS).len();
    println!("orientations matching the anchors: {orientations}");
    let (x, y) = part_two(&lights, &grid, &ANCHORS, TARGET);
    println!("part 2: {x},{y}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";

    /// The part 2 example: where lights 1, 2 and 3 are put, and where 7 ends up.
    const EXAMPLE_ANCHORS: [(Id, Pos); 3] = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];

    #[test]
    fn example_unfolds_to_a_grid() {
        let (lights, grid) = unfold_checked(EXAMPLE);
        assert_eq!(grid.n, 3);
        // The unfolding is only determined up to reflection and rotation, so
        // check the shape: a corner has two wires, an edge light three, and
        // the middle light four.
        for row in 0..3 {
            for col in 0..3 {
                let on_edge = usize::from(row == 0 || row == 2) + usize::from(col == 0 || col == 2);
                assert_eq!(lights.adj[grid.cells[row][col]].len(), 4 - on_edge, "({row},{col})");
            }
        }
    }

    #[test]
    fn example_part_one_is_6() {
        let (lights, grid) = unfold_checked(EXAMPLE);
        assert_eq!(part_one(&lights, &grid), 6);
        assert_eq!(lights.ids[lights.centre()], 6);
    }

    #[test]
    fn example_part_two_is_12_22() {
        let (lights, grid) = unfold_checked(EXAMPLE);
        assert_eq!(grid.orientations(&lights, &EXAMPLE_ANCHORS).len(), 1);
        assert_eq!(part_two(&lights, &grid, &EXAMPLE_ANCHORS, 7), (12, 22));
        // The anchors themselves land where they should.
        let where_is = grid.oriented(&lights, &EXAMPLE_ANCHORS);
        for &(id, at) in &EXAMPLE_ANCHORS {
            assert_eq!(where_is(lights.index_of(id).unwrap()), at);
        }
    }

    #[test]
    fn wires_may_be_listed_from_either_end() {
        let shuffled = "3-8,1\n8-3,7,6\n2-9,5\n9-6,4,2\n7-8,5\n6-1,5,9,8\n4-1,9\n1-3,6,4\n5-6,7,2\n";
        let (lights, grid) = unfold_checked(shuffled);
        assert_eq!(part_one(&lights, &grid), 6);
        assert_eq!(part_two(&lights, &grid, &EXAMPLE_ANCHORS, 7), (12, 22));
    }

    #[test]
    fn real_input_anchors_are_consistent_with_the_grid() {
        let (lights, grid) = unfold_checked(&read_input("inputs/day-06a.txt"));
        // Wire distances between the anchors must equal the distances between
        // the coordinates they are given, independent of the unfolding.
        for (i, j) in [(0, 1), (0, 2), (1, 2)] {
            assert_eq!(
                lights.distance(ANCHORS[i].0, ANCHORS[j].0),
                manhattan(ANCHORS[i].1, ANCHORS[j].1),
                "lights {} and {}",
                ANCHORS[i].0,
                ANCHORS[j].0
            );
        }
        // Three lights that are not in a line pin down a single orientation.
        assert_eq!(grid.orientations(&lights, &ANCHORS).len(), 1);
        assert!(lights.index_of(TARGET).is_some());
    }

    #[test]
    fn real_input_part_two_agrees_with_wire_distances() {
        let (lights, grid) = unfold_checked(&read_input("inputs/day-06a.txt"));
        let at = part_two(&lights, &grid, &ANCHORS, TARGET);
        // Checked against the raw graph: no unfolding involved.
        for &(id, coordinate) in &ANCHORS {
            assert_eq!(lights.distance(TARGET, id), manhattan(at, coordinate));
        }
    }
}
