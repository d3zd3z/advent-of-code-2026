//! Day 3: foggy forest.
//! Part 1: count how many times four trees occur exactly at the four corners
//!         of a grid-aligned square.
//! Part 2: same count, but squares may be at any rotation.

use aoc::read_input;

/// A parsed tree map.
struct Forest {
    width: usize,
    height: usize,
    /// occ[y * width + x] is true when cell (x, y) holds a tree.
    occ: Vec<bool>,
}

impl Forest {
    fn new(input: &str) -> Self {
        let rows: Vec<&[u8]> = input
            .lines()
            .map(|l| l.trim().as_bytes())
            .filter(|l| !l.is_empty())
            .collect();
        let height = rows.len();
        let width = rows.iter().map(|r| r.len()).max().unwrap_or(0);
        let mut occ = vec![false; width * height];
        for (y, row) in rows.iter().enumerate() {
            for (x, &c) in row.iter().enumerate() {
                if c == b'#' {
                    occ[y * width + x] = true;
                }
            }
        }
        Forest {
            width,
            height,
            occ,
        }
    }

    fn has(&self, x: usize, y: usize) -> bool {
        self.occ[y * self.width + x]
    }

    /// Part 1: count the axis-aligned squares whose four corners are all
    /// trees.
    ///
    /// Every such square has a top edge (a pair of trees in one row) and a
    /// matching bottom edge `d` rows below it, where `d` is the edge length.
    /// So scan every pair of trees in the same row: if the row `d` above or
    /// below also has trees in both columns, we found a square's horizontal
    /// edge. Each square is detected once from its top edge and once from its
    /// bottom edge, hence the final division by 2.
    fn count_axis_aligned(&self) -> u64 {
        let mut hits = 0u64;
        for y in 0..self.height {
            let xs: Vec<usize> = (0..self.width).filter(|&x| self.has(x, y)).collect();
            for i in 0..xs.len() {
                for j in (i + 1)..xs.len() {
                    let d = xs[j] - xs[i]; // horizontal edge length, >= 1
                    // Candidate rows for the opposite edge: d rows up or down.
                    for ny in [y.checked_add(d), y.checked_sub(d)]
                        .into_iter()
                        .flatten()
                        .filter(|&ny| ny < self.height)
                    {
                        if self.has(xs[i], ny) && self.has(xs[j], ny) {
                            hits += 1;
                        }
                    }
                }
            }
        }
        hits / 2
    }

    /// Part 2: count the squares whose four corners are all trees, allowing
    /// any rotation.
    ///
    /// For every ordered pair of distinct trees (A, B), treat A→B as one edge
    /// of a candidate square and rotate the edge vector by 90°: with
    /// v = B − A, the remaining corners would be A + perp(v) and B + perp(v),
    /// where perp(dx, dy) = (−dy, dx). If both are trees, that is a genuine
    /// square (non-degenerate since A ≠ B). Each square is reconstructed
    /// exactly once per directed edge walked around its perimeter — four per
    /// square — hence the final division by 4.
    fn count_any_rotation(&self) -> u64 {
        let trees: Vec<(usize, usize)> = (0..self.height)
            .flat_map(|y| (0..self.width).map(move |x| (x, y)))
            .filter(|&(x, y)| self.has(x, y))
            .collect();
        let mut hits = 0u64;
        for &(xi, yi) in &trees {
            for &(xj, yj) in &trees {
                if (xi, yi) == (xj, yj) {
                    continue;
                }
                let dx = xj as isize - xi as isize;
                let dy = yj as isize - yi as isize;
                let cx = xi as isize - dy; // A + perp(v)
                let cy = yi as isize + dx;
                let ex = xj as isize - dy; // B + perp(v)
                let ey = yj as isize + dx;
                if cx < 0 || cy < 0 || ex < 0 || ey < 0 {
                    continue;
                }
                let (cx, cy, ex, ey) = (cx as usize, cy as usize, ex as usize, ey as usize);
                if cx >= self.width
                    || cy >= self.height
                    || ex >= self.width
                    || ey >= self.height
                {
                    continue;
                }
                if self.has(cx, cy) && self.has(ex, ey) {
                    hits += 1;
                }
            }
        }
        hits / 4
    }
}

fn part1(input: &str) -> u64 {
    Forest::new(input).count_axis_aligned()
}

fn part2(input: &str) -> u64 {
    Forest::new(input).count_any_rotation()
}

fn main() {
    let input = read_input("inputs/day-03a.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(rows: &[&str]) -> String {
        rows.join("\n")
    }

    #[test]
    fn part1_examples_with_one_square() {
        assert_eq!(
            part1(&map(&["#...#", ".....", ".....", ".....", "#...#"])),
            1
        );
        assert_eq!(
            part1(&map(&[".#..#", ".....", ".....", ".#..#", "....."])),
            1
        );
        assert_eq!(
            part1(&map(&[".....", ".....", ".##..", ".##..", "....."])),
            1
        );
        assert_eq!(
            part1(&map(&["#.###", ".##.#", "##.##", ".#.#.", ".##.#"])),
            1
        );
    }

    #[test]
    fn part1_examples_with_two_squares() {
        assert_eq!(part1(&map(&["#..#", ".##.", ".##.", "#..#"])), 2);
        assert_eq!(
            part1(&map(&["#...#", ".....", "..#.#", ".....", "#.#.#"])),
            2
        );
        assert_eq!(
            part1(&map(&[
                "#...#..",
                ".......",
                "..#...#",
                ".......",
                "#...#..",
                ".......",
                "..#...#",
            ])),
            2
        );
        assert_eq!(
            part1(&map(&[".##..", ".##.#", ".....", "#.##.", "..##."])),
            2
        );
    }

    #[test]
    fn part1_examples_with_five_and_thirty_squares() {
        assert_eq!(
            part1(&map(&["#.#.#", ".....", "#.#.#", ".....", "#.#.#"])),
            5
        );
        assert_eq!(
            part1(&map(&["#####", "#####", "#####", "#####", "#####"])),
            30
        );
    }

    #[test]
    fn part1_degenerate_maps() {
        assert_eq!(part1(""), 0);
        assert_eq!(part1("#"), 0);
        assert_eq!(part1("#\n.\n#"), 0); // collinear, no square
    }

    #[test]
    fn part2_examples_with_one_square() {
        assert_eq!(
            part2(&map(&["#...#", ".....", ".....", ".....", "#...#"])),
            1
        );
        assert_eq!(
            part2(&map(&[".#...", "....#", ".....", "#....", "...#."])),
            1
        );
        assert_eq!(
            part2(&map(&["..#..", ".....", "#...#", ".....", "..#.."])),
            1
        );
        assert_eq!(
            part2(&map(&[
                "....#..",
                ".......",
                "#......",
                ".......",
                "......#",
                ".......",
                "..#....",
            ])),
            1
        );
    }

    #[test]
    fn part2_examples_with_six_squares() {
        assert_eq!(
            part2(&map(&[
                "#..#..#",
                ".......",
                ".......",
                "#..#..#",
                ".......",
                ".......",
                "#..#..#",
            ])),
            6
        );
        assert_eq!(
            part2(&map(&[
                "..#....",
                "....#..",
                ".#....#",
                "...#...",
                "#....#.",
                "..#....",
                "....#..",
            ])),
            6
        );
    }

    #[test]
    fn part2_example_with_five_squares() {
        // The part-1 "one square" map gains four rotated squares.
        assert_eq!(
            part2(&map(&["#.###", ".##.#", "##.##", ".#.#.", ".##.#"])),
            5
        );
    }

    #[test]
    fn part2_example_with_196_squares() {
        let full = ["#######"; 7];
        assert_eq!(part2(&map(&full)), 196);
    }

    #[test]
    fn part2_degenerate_maps() {
        assert_eq!(part2(""), 0);
        assert_eq!(part2("#"), 0);
        assert_eq!(part2("#\n.\n#"), 0);
    }

    #[test]
    fn part2_never_below_part1() {
        // Rotated counting is a superset of grid-aligned counting.
        for rows in [
            vec!["#.#.#", ".....", "#.#.#", ".....", "#.#.#"],
            vec!["#####"; 5],
            vec!["#.###", ".##.#", "##.##", ".#.#.", ".##.#"],
        ] {
            let m = rows.join("\n");
            assert!(part2(&m) >= part1(&m));
        }
    }
}