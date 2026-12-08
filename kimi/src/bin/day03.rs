//! Day 3: Foggy Forest
//!
//! Count the number of grid-aligned squares whose four corners are all
//! trees (`#`). For each pair of trees in the same row, treat them as the
//! top edge of a candidate square and check the two corners `d` rows below,
//! where `d` is the distance between the pair. Each square is counted once.

use std::collections::HashSet;

/// Number of tree-cornered, grid-aligned squares in the map.
fn part1(map: &str) -> u64 {
    let mut trees: HashSet<(usize, usize)> = HashSet::new();
    // Columns containing a tree, per row.
    let mut rows: Vec<Vec<usize>> = Vec::new();
    for (r, line) in map.lines().enumerate() {
        let mut cols = Vec::new();
        for (c, ch) in line.chars().enumerate() {
            if ch == '#' {
                trees.insert((r, c));
                cols.push(c);
            }
        }
        rows.push(cols);
    }

    let mut count = 0u64;
    for (r, cols) in rows.iter().enumerate() {
        for (i, &c1) in cols.iter().enumerate() {
            for &c2 in &cols[i + 1..] {
                let d = c2 - c1;
                let r2 = r + d;
                if trees.contains(&(r2, c1)) && trees.contains(&(r2, c2)) {
                    count += 1;
                }
            }
        }
    }
    count
}

/// Number of tree-cornered squares at any rotation. For each ordered pair
/// of trees P -> Q with side vector v = (dr, dc), the square on the
/// perpendicular side has its other corners at P + perp(v) and Q + perp(v)
/// with perp(dr, dc) = (-dc, dr). Every square is found exactly once per
/// side (4 times total), so the tally is divided by 4.
fn part2(map: &str) -> u64 {
    let mut trees: Vec<(i64, i64)> = Vec::new();
    for (r, line) in map.lines().enumerate() {
        for (c, ch) in line.chars().enumerate() {
            if ch == '#' {
                trees.push((r as i64, c as i64));
            }
        }
    }
    let set: HashSet<(i64, i64)> = trees.iter().copied().collect();

    let mut count = 0u64;
    for &(r1, c1) in &trees {
        for &(r2, c2) in &trees {
            if (r1, c1) == (r2, c2) {
                continue;
            }
            let (dr, dc) = (r2 - r1, c2 - c1);
            let (pr, pc) = (-dc, dr);
            if set.contains(&(r1 + pr, c1 + pc)) && set.contains(&(r2 + pr, c2 + pc)) {
                count += 1;
            }
        }
    }
    count / 4
}

fn main() {
    let input = aoc::read_input("inputs/day-03a.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_squares() {
        let maps = [
            "#...#\n.....\n.....\n.....\n#...#",
            ".#..#\n.....\n.....\n.#..#\n.....",
            ".....\n.....\n.##..\n.##..\n.....",
            "#.###\n.##.#\n##.##\n.#.#.\n.##.#",
        ];
        for map in maps {
            assert_eq!(part1(map), 1, "map:\n{map}");
        }
    }

    #[test]
    fn double_squares() {
        let maps = [
            "#..#\n.##.\n.##.\n#..#",
            "#...#\n.....\n..#.#\n.....\n#.#.#",
            "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
            ".##..\n.##.#\n.....\n#.##.\n..##.",
        ];
        for map in maps {
            assert_eq!(part1(map), 2, "map:\n{map}");
        }
    }

    #[test]
    fn five_squares() {
        let map = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
        assert_eq!(part1(map), 5);
    }

    #[test]
    fn thirty_squares() {
        let map = "#####\n#####\n#####\n#####\n#####";
        assert_eq!(part1(map), 30);
    }

    #[test]
    fn part2_single_squares() {
        let maps = [
            "#...#\n.....\n.....\n.....\n#...#",
            ".#...\n....#\n.....\n#....\n...#.",
            "..#..\n.....\n#...#\n.....\n..#..",
            "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
        ];
        for map in maps {
            assert_eq!(part2(map), 1, "map:\n{map}");
        }
    }

    #[test]
    fn part2_six_squares() {
        let maps = [
            "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
            "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
        ];
        for map in maps {
            assert_eq!(part2(map), 6, "map:\n{map}");
        }
    }

    #[test]
    fn part2_five_squares() {
        let map = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";
        assert_eq!(part2(map), 5);
    }

    #[test]
    fn part2_196_squares() {
        let map = "#######\n#######\n#######\n#######\n#######\n#######\n#######";
        assert_eq!(part2(map), 196);
    }
}
