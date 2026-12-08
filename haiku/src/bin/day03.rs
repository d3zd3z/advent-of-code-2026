//! Day 3: Foggy Forest.
//!
//! Part 1: the map is a grid of trees (`#`) and ground (`.`). Count the
//! grid-aligned squares of any size (side >= 1) whose four corners are all
//! trees.

use aoc::read_input;

/// Parse the map into rows of booleans (`true` = tree).
fn parse(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| l.bytes().map(|b| b == b'#').collect())
        .collect()
}

/// Number of squares whose corners are all trees. A square is identified by
/// its top-left corner `(r, c)` and side `d >= 1`; the other corners are
/// `(r, c + d)`, `(r + d, c)` and `(r + d, c + d)`.
fn part1(input: &str) -> u64 {
    let grid = parse(input);
    let rows = grid.len();
    let tree = |r: usize, c: usize| grid.get(r).and_then(|row| row.get(c)).copied().unwrap_or(false);
    let mut count: u64 = 0;
    for r in 0..rows {
        let cols = grid[r].len();
        for c in 0..cols {
            if !grid[r][c] {
                continue;
            }
            for d in 1..rows.max(cols) {
                if tree(r, c + d) && tree(r + d, c) && tree(r + d, c + d) {
                    count += 1;
                }
            }
        }
    }
    count
}

/// Part 2: squares at any rotation. Every square has four edges that, walked
/// counter-clockwise, have the interior on their left. For each ordered pair of
/// distinct trees `(a, b)` taken as such an edge, the other two corners are
/// `b + p` and `a + p` where `p` is `v = b - a` rotated 90 degrees CCW. Each
/// square is therefore counted once per CCW edge, i.e. four times.
fn part2(input: &str) -> u64 {
    let grid = parse(input);
    let is_tree = |r: i64, c: i64| {
        r >= 0
            && c >= 0
            && grid
                .get(r as usize)
                .and_then(|row| row.get(c as usize))
                .copied()
                .unwrap_or(false)
    };
    let trees: Vec<(i64, i64)> = grid
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &t)| t)
                .map(move |(c, _)| (r as i64, c as i64))
        })
        .collect();

    let mut count: u64 = 0;
    for &(ar, ac) in &trees {
        for &(br, bc) in &trees {
            if (ar, ac) == (br, bc) {
                continue;
            }
            // Side vector v = (dr, dc); its CCW perpendicular in (row, col)
            // coordinates is (-dc, dr).
            let (dr, dc) = (br - ar, bc - ac);
            let (pr, pc) = (-dc, dr);
            if is_tree(br + pr, bc + pc) && is_tree(ar + pr, ac + pc) {
                count += 1;
            }
        }
    }
    count / 4
}

fn main() {
    let input = read_input("inputs/day-03a.txt");
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(map: &str, expected: u64) {
        assert_eq!(part1(map), expected, "map:\n{map}");
    }

    #[test]
    fn one_square_maps() {
        check("#...#\n.....\n.....\n.....\n#...#", 1);
        check(".#..#\n.....\n.....\n.#..#\n.....", 1);
        check(".....\n.....\n.##..\n.##..\n.....", 1);
        check("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1);
    }

    #[test]
    fn two_square_maps() {
        check("#..#\n.##.\n.##.\n#..#", 2);
        check("#...#\n.....\n..#.#\n.....\n#.#.#", 2);
        check("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#", 2);
        check(".##..\n.##.#\n.....\n#.##.\n..##.", 2);
    }

    #[test]
    fn large_maps() {
        check("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5);
        check("#####\n#####\n#####\n#####\n#####", 30);
    }

    fn check2(map: &str, expected: u64) {
        assert_eq!(part2(map), expected, "map:\n{map}");
    }

    #[test]
    fn part2_one_square_maps() {
        check2("#...#\n.....\n.....\n.....\n#...#", 1);
        check2(".#...\n....#\n.....\n#....\n...#.", 1);
        check2("..#..\n.....\n#...#\n.....\n..#..", 1);
        check2("....#..\n.......\n#......\n.......\n......#\n.......\n..#....", 1);
    }

    #[test]
    fn part2_six_square_maps() {
        check2("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#", 6);
        check2("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..", 6);
    }

    #[test]
    fn part2_larger_maps() {
        check2("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5);
        check2("#######\n#######\n#######\n#######\n#######\n#######\n#######", 196);
    }
}
