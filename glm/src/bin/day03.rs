//! Day 3: Foggy Forest
//!
//! The input is a map of the forest: a grid where `#` marks a tree and `.`
//! marks bare ground. Only the corners of a square matter; trees elsewhere
//! on or inside it are irrelevant.
//!
//! Part 1 asks how many grid-aligned squares have a tree at each of their
//! four corners. Part 2 asks the same for squares at any rotation.

use aoc::read_input;

/// A position on the map, as `(row, column)`. Arithmetic on positions can
/// leave the map (giving negative coordinates); no such position holds a
/// tree.
type Pos = (i64, i64);

/// The quarter turn of an offset: the same length, at a right angle to it.
fn quarter_turn(offset: Pos) -> Pos {
    let (rows, cols) = offset;
    (-cols, rows)
}

/// A map of the forest. `rows[r][c]` is `b'#'` when a tree stands at row
/// `r`, column `c`, and `b'.'` for bare ground.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Forest {
    rows: Vec<Vec<u8>>,
}

impl Forest {
    /// Parse a map. Blank lines are ignored and trailing whitespace is
    /// stripped from every line; any character other than `#` and `.` is an
    /// error.
    fn parse(input: &str) -> Forest {
        let rows = input
            .lines()
            .map(str::trim_end)
            .filter(|line| !line.is_empty())
            .map(|line| {
                line.bytes()
                    .map(|b| match b {
                        b'#' | b'.' => b,
                        _ => panic!("invalid map cell {:?}", b as char),
                    })
                    .collect()
            })
            .collect();
        Forest { rows }
    }

    /// The positions of all trees on the map, in reading order.
    fn trees(&self) -> Vec<Pos> {
        self.rows
            .iter()
            .enumerate()
            .flat_map(|(row, cells)| {
                cells.iter().enumerate().filter_map(move |(col, &cell)| {
                    (cell == b'#').then(|| (row as i64, col as i64))
                })
            })
            .collect()
    }

    /// Whether a tree stands at `pos`. Positions off the map never hold a
    /// tree.
    fn has_tree(&self, pos: Pos) -> bool {
        let (Ok(row), Ok(col)) = (usize::try_from(pos.0), usize::try_from(pos.1)) else {
            return false;
        };
        self.rows.get(row).and_then(|cells| cells.get(col)) == Some(&b'#')
    }

    /// Whether the axis-aligned square with its top-left corner at
    /// `top_left` and sides spanning `side` steps has trees at all four
    /// corners.
    fn has_aligned_square(&self, top_left: Pos, side: i64) -> bool {
        let (row, col) = top_left;
        [
            top_left,
            (row, col + side),
            (row + side, col),
            (row + side, col + side),
        ]
        .into_iter()
        .all(|pos| self.has_tree(pos))
    }
}

/// Count the grid-aligned squares whose four corners all hold a tree.
///
/// Every such square is determined by its top side: two trees in the same
/// row, `side` columns apart. The square exists when the row `side` further
/// down holds trees below both of them.
fn count_aligned_squares(forest: &Forest) -> u64 {
    let mut count = 0;
    for (row, cells) in forest.rows.iter().enumerate() {
        for (col, &cell) in cells.iter().enumerate() {
            if cell != b'#' {
                continue;
            }
            for (far_col, &far_cell) in cells.iter().enumerate().skip(col + 1) {
                if far_cell == b'#'
                    && forest.has_aligned_square((row as i64, col as i64), (far_col - col) as i64)
                {
                    count += 1;
                }
            }
        }
    }
    count
}

/// Count the squares -- at any rotation -- whose four corners all hold a
/// tree.
///
/// Each of the four sides of a square determines it: for adjacent corners
/// `from` and `to`, the other two corners lie one quarter turn of the side
/// away from `from` and from `to`. There are exactly two squares on a given
/// pair of positions as a side, one on either side of it, so every unordered
/// pair of trees is tried as a side in both directions. A square is found
/// once per side, four times in total.
fn count_squares_any_rotation(forest: &Forest) -> u64 {
    let trees = forest.trees();
    let mut count = 0;
    for (i, &a) in trees.iter().enumerate() {
        for &b in trees.iter().skip(i + 1) {
            for (from, to) in [(a, b), (b, a)] {
                let turn = quarter_turn((to.0 - from.0, to.1 - from.1));
                let far = (to.0 + turn.0, to.1 + turn.1);
                let near = (from.0 + turn.0, from.1 + turn.1);
                if forest.has_tree(far) && forest.has_tree(near) {
                    count += 1;
                }
            }
        }
    }
    count / 4
}

/// Part 1: the number of grid-aligned squares in the map.
fn part1(forest: &Forest) -> u64 {
    count_aligned_squares(forest)
}

/// Part 2: the number of squares in the map at any rotation.
fn part2(forest: &Forest) -> u64 {
    count_squares_any_rotation(forest)
}

fn main() {
    let input = read_input("inputs/day-03a.txt");
    let forest = Forest::parse(&input);

    // Log the size of the map and its number of trees to stderr.
    let width = forest.rows.iter().map(Vec::len).max().unwrap_or(0);
    let trees = forest.trees().len();
    eprintln!("map: {} rows x {} columns, {trees} trees", forest.rows.len(), width);

    let aligned = part1(&forest);
    let all = part2(&forest);
    // The squares at other rotations are the difference between the parts.
    eprintln!("squares: {aligned} grid-aligned, {} rotated", all - aligned);

    println!("Part 1: {aligned}");
    println!("Part 2: {all}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(map: &str, expected: u64) {
        let forest = Forest::parse(map);
        assert_eq!(part1(&forest), expected, "part 1, {map:?}");
        // Part 2 counts every square that part 1 counts, and more.
        assert!(part2(&forest) >= expected, "part 2, {map:?}");
    }

    fn check_both(map: &str, aligned: u64, any_rotation: u64) {
        let forest = Forest::parse(map);
        assert_eq!(part1(&forest), aligned, "part 1, {map:?}");
        assert_eq!(part2(&forest), any_rotation, "part 2, {map:?}");
    }

    /// The part 1 examples: (map, grid-aligned squares).
    const PART1_EXAMPLES: [(&str, u64); 10] = [
        // One square each.
        ("#...#\n.....\n.....\n.....\n#...#", 1),
        (".#..#\n.....\n.....\n.#..#\n.....", 1),
        (".....\n.....\n.##..\n.##..\n.....", 1),
        ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1),
        // Two squares each.
        ("#..#\n.##.\n.##.\n#..#", 2),
        ("#...#\n.....\n..#.#\n.....\n#.#.#", 2),
        ("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#", 2),
        (".##..\n.##.#\n.....\n#.##.\n..##.", 2),
        // Four small squares and one large.
        ("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5),
        // A full 5x5 grid.
        ("#####\n#####\n#####\n#####\n#####", 30),
    ];

    #[test]
    fn part1_examples() {
        for (map, aligned) in PART1_EXAMPLES {
            check(map, aligned);
        }
    }

    /// The part 2 examples: (map, grid-aligned squares, squares at any
    /// rotation).
    const PART2_EXAMPLES: [(&str, u64, u64); 8] = [
        // One square each: the first grid-aligned, the others rotated.
        ("#...#\n.....\n.....\n.....\n#...#", 1, 1),
        (".#...\n....#\n.....\n#....\n...#.", 0, 1),
        ("..#..\n.....\n#...#\n.....\n..#..", 0, 1),
        (
            "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
            0,
            1,
        ),
        // Six squares each: four small squares, a medium one and a large one.
        (
            "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
            5,
            6,
        ),
        (
            "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
            0,
            6,
        ),
        // Five squares.
        ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1, 5),
        // A full 7x7 grid.
        (
            "#######\n#######\n#######\n#######\n#######\n#######\n#######",
            91,
            196,
        ),
    ];

    #[test]
    fn part2_examples() {
        for (map, aligned, any) in PART2_EXAMPLES {
            check_both(map, aligned, any);
        }
    }

    #[test]
    fn only_corners_matter() {
        // Trees on the edges or inside a square don't interfere...
        check("###\n###\n###", 5);
        // ...and a diamond of trees is not a grid-aligned square...
        check_both(".#.\n#.#\n.#.", 0, 1);
        // ...but four trees that don't form a square are just four trees.
        check_both("....\n.##.\n.##.\n...#", 1, 1);
    }

    #[test]
    fn degenerate_maps() {
        check_both("", 0, 0);
        check_both("....\n....", 0, 0);
        check_both("#", 0, 0);
        check_both("#\n#", 0, 0);
        // A line of trees never encloses a square.
        check_both("#.\n#.\n#.\n#.", 0, 0);
        check_both("####", 0, 0);
    }

    #[test]
    fn surrounding_whitespace_is_ignored() {
        // Blank lines and trailing whitespace (such as a final newline or a
        // carriage return) are tolerated.
        check_both("\n#...#  \n.....\n.....\n.....\n#...#\n\n", 1, 1);
        check_both("#...#\r\n.....\r\n.....\r\n.....\r\n#...#\r\n", 1, 1);
    }

    #[test]
    #[should_panic(expected = "invalid map cell")]
    fn unknown_cell_is_rejected() {
        Forest::parse("#.x.");
    }

    /// A second way to count the same squares: by their diagonals. Two trees
    /// `a` and `b` are opposite corners of some square exactly when the two
    /// positions half a quarter turn of the diagonal away from its midpoint
    /// are also trees. Those positions only lie on the grid when the row
    /// and column differences of the diagonal have the same parity. Each
    /// square is found once per diagonal.
    fn count_squares_by_diagonals(forest: &Forest) -> u64 {
        let trees = forest.trees();
        let mut count = 0;
        for (i, &(ar, ac)) in trees.iter().enumerate() {
            for &(br, bc) in trees.iter().skip(i + 1) {
                let (dr, dc) = (br - ar, bc - ac);
                if (dr + dc) % 2 != 0 {
                    continue;
                }
                let (tr, tc) = quarter_turn((dr, dc));
                let others = [
                    (ar + (dr + tr) / 2, ac + (dc + tc) / 2),
                    (ar + (dr - tr) / 2, ac + (dc - tc) / 2),
                ];
                if others.iter().all(|&pos| forest.has_tree(pos)) {
                    count += 1;
                }
            }
        }
        count / 2
    }

    /// Whether four positions are the corners of a square, judged only by
    /// the distances between them: a square has four equal sides and two
    /// equal diagonals, each twice a side in squared length.
    fn are_corners_of_a_square([a, b, c, d]: [Pos; 4]) -> bool {
        let points = [a, b, c, d];
        let mut squared = Vec::with_capacity(6);
        for i in 0..4 {
            for j in i + 1..4 {
                let (dr, dc) = (points[i].0 - points[j].0, points[i].1 - points[j].1);
                squared.push(dr * dr + dc * dc);
            }
        }
        squared.sort_unstable();
        let side = squared[0];
        side > 0 && squared[..4].iter().all(|&d| d == side) && squared[4] == 2 * side
    }

    /// A third way to count: look at every set of four trees and keep those
    /// forming a square. Too slow for real maps, but it follows the
    /// definition directly.
    fn count_squares_by_definition(forest: &Forest) -> u64 {
        let trees = forest.trees();
        let n = trees.len();
        let mut count = 0;
        for a in 0..n {
            for b in a + 1..n {
                for c in b + 1..n {
                    for d in c + 1..n {
                        let corners = [trees[a], trees[b], trees[c], trees[d]];
                        count += are_corners_of_a_square(corners) as u64;
                    }
                }
            }
        }
        count
    }

    #[test]
    fn methods_agree_on_the_examples() {
        for map in PART1_EXAMPLES
            .iter()
            .map(|(map, _)| *map)
            .chain(PART2_EXAMPLES.iter().map(|(map, _, _)| *map))
        {
            let forest = Forest::parse(map);
            let any = part2(&forest);
            assert_eq!(count_squares_by_diagonals(&forest), any, "{map:?}");
            assert_eq!(count_squares_by_definition(&forest), any, "{map:?}");
            assert_eq!(count_aligned_squares(&forest), part1(&forest), "{map:?}");
        }
    }

    #[test]
    fn full_grid_has_the_known_number_of_squares() {
        // A full n x n grid holds (n - s)^2 grid-aligned squares of side s.
        let mut aligned_total = 0;
        for n in 1..=8 {
            let forest = Forest { rows: vec![vec![b'#'; n]; n] };
            aligned_total += (n - 1) * (n - 1);
            assert_eq!(part1(&forest), aligned_total as u64, "n = {n}");
        }
        // In total, a grid of n x n points holds n^2 (n^2 - 1) / 12 squares
        // of any rotation: 6 for 3x3, 20 for 4x4, 50 for 5x5, 105 for 6x6
        // and 196 for 7x7.
        for n in 1..=7 {
            let forest = Forest { rows: vec![vec![b'#'; n]; n] };
            let n2 = (n * n) as u64;
            let expected = n2 * (n2 - 1) / 12;
            assert_eq!(part2(&forest), expected, "n = {n}");
            assert_eq!(count_squares_by_diagonals(&forest), expected, "n = {n}");
            if n <= 6 {
                assert_eq!(count_squares_by_definition(&forest), expected, "n = {n}");
            }
        }
    }

    /// A tiny deterministic random number generator (xorshift64).
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            self.0 = x;
            x
        }
    }

    #[test]
    fn methods_agree_on_random_maps() {
        let mut rng = Rng(0x2545_F491_4F6C_DD1D);
        for _ in 0..400 {
            // Maps of up to 6x6 cells, sparse or dense.
            let height = 1 + rng.next() % 6;
            let width = 1 + rng.next() % 6;
            let density = [20, 50, 90][(rng.next() % 3) as usize];
            let map: String = (0..height)
                .map(|_| {
                    (0..width)
                        .map(|_| if rng.next() % 100 < density { '#' } else { '.' })
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join("\n");

            let forest = Forest::parse(&map);
            let expected = count_squares_by_definition(&forest);
            assert_eq!(part2(&forest), expected, "{map:?}");
            assert_eq!(count_squares_by_diagonals(&forest), expected, "{map:?}");
            assert!(part1(&forest) <= expected, "{map:?}");
        }
    }

    /// A window into a map: the rows from `top` and the columns from
    /// `left` on, at most `size` of each.
    fn window(forest: &Forest, top: usize, left: usize, size: usize) -> Forest {
        Forest {
            rows: forest.rows[top..top + size]
                .iter()
                .map(|cells| cells[left..left + size].to_vec())
                .collect(),
        }
    }

    #[test]
    fn all_methods_agree_on_windows_of_real_input() {
        // Four-tree subsets are too many for the whole map, but windows of it
        // are small enough. A square is a square whatever lies around it, so
        // counting within a window is a valid test.
        let Ok(input) = std::fs::read_to_string("inputs/day-03a.txt") else {
            return;
        };
        let forest = Forest::parse(&input);
        let (height, width) = (forest.rows.len(), forest.rows[0].len());
        for (top, left) in [(0, 0), (height - 30, width - 30), (70, 20), (10, 100)] {
            let view = window(&forest, top, left, 30);
            assert!(view.trees().len() < 120, "window too crowded to check");
            let any = part2(&view);
            assert_eq!(any, count_squares_by_definition(&view), "{top},{left}");
            assert_eq!(any, count_squares_by_diagonals(&view), "{top},{left}");
            assert!(any > 0, "the window holds no square");
        }
    }

    #[test]
    fn methods_agree_on_real_input() {
        // Skipped when the puzzle input is not next to the crate (tests run
        // from there).
        let Ok(input) = std::fs::read_to_string("inputs/day-03a.txt") else {
            return;
        };
        let forest = Forest::parse(&input);
        let aligned = part1(&forest);
        let any = part2(&forest);
        assert_eq!(count_squares_by_diagonals(&forest), any);
        assert_eq!(count_aligned_squares(&forest), aligned);

        // Part 1 by trying every top-left position and side length.
        let height = forest.rows.len();
        let width = forest.rows.iter().map(Vec::len).max().unwrap_or(0);
        let mut brute = 0;
        for row in 0..height as i64 {
            for col in 0..width as i64 {
                for side in 1..=(width.max(height)) as i64 {
                    brute += forest.has_aligned_square((row, col), side) as u64;
                }
            }
        }
        assert_eq!(aligned, brute);
    }
}
