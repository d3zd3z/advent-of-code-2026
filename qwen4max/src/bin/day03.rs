//! Day 3: Foggy Forest — count squares whose four corners are all trees
//! (`#`): grid-aligned only (part 1) and at any rotation (part 2).

/// Count squares: for every pair of rows `d` apart, a square of side `d`
/// exists at column `c` when both rows have trees at `c` and `c + d`.
fn part1(input: &str) -> u64 {
    let grid: Vec<&[u8]> = input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.as_bytes())
        .collect();
    let height = grid.len();
    let width = grid.first().map_or(0, |r| r.len());

    let mut total = 0u64;
    for r1 in 0..height {
        for r2 in (r1 + 1)..height {
            let d = r2 - r1;
            if d >= width {
                break;
            }
            let (top, bottom) = (grid[r1], grid[r2]);
            for c in 0..width - d {
                if top[c] == b'#'
                    && top[c + d] == b'#'
                    && bottom[c] == b'#'
                    && bottom[c + d] == b'#'
                {
                    total += 1;
                }
            }
        }
    }
    total
}

/// Count squares at any rotation. Treat each ordered pair of trees `(P, Q)`
/// as a directed edge; rotating the edge vector 90 degrees gives the other
/// two corners `P + v'` and `Q + v'`. Each square is found exactly once per
/// directed edge (4 times), so divide the total by 4.
fn part2(input: &str) -> u64 {
    let grid: Vec<&[u8]> = input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.as_bytes())
        .collect();
    let h = grid.len() as i32;
    let w = grid.first().map_or(0, |r| r.len()) as i32;

    let trees: Vec<(i32, i32)> = grid
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &b)| b == b'#')
                .map(move |(c, _)| (r as i32, c as i32))
        })
        .collect();

    let is_tree = |r: i32, c: i32| -> bool {
        r >= 0 && r < h && c >= 0 && c < w && grid[r as usize][c as usize] == b'#'
    };

    let mut count = 0u64;
    for &(r1, c1) in &trees {
        for &(r2, c2) in &trees {
            if (r1, c1) == (r2, c2) {
                continue;
            }
            let (dr, dc) = (r2 - r1, c2 - c1);
            // Rotate the edge vector 90 degrees: (dr, dc) -> (-dc, dr).
            if is_tree(r1 - dc, c1 + dr) && is_tree(r2 - dc, c2 + dr) {
                count += 1;
            }
        }
    }
    assert_eq!(count % 4, 0);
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
    fn examples_one_square() {
        assert_eq!(part1("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(part1(".#..#\n.....\n.....\n.#..#\n....."), 1);
        assert_eq!(part1(".....\n.....\n.##..\n.##..\n....."), 1);
        assert_eq!(part1("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 1);
    }

    #[test]
    fn examples_two_squares() {
        assert_eq!(part1("#..#\n.##.\n.##.\n#..#"), 2);
        assert_eq!(part1("#...#\n.....\n..#.#\n.....\n#.#.#"), 2);
        assert_eq!(
            part1("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"),
            2
        );
        assert_eq!(part1(".##..\n.##.#\n.....\n#.##.\n..##."), 2);
    }

    #[test]
    fn examples_larger() {
        assert_eq!(part1("#.#.#\n.....\n#.#.#\n.....\n#.#.#"), 5);
        assert_eq!(part1("#####\n#####\n#####\n#####\n#####"), 30);
    }

    #[test]
    fn examples_part2_one_square() {
        assert_eq!(part2("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(part2(".#...\n....#\n.....\n#....\n...#."), 1);
        assert_eq!(part2("..#..\n.....\n#...#\n.....\n..#.."), 1);
        assert_eq!(
            part2("....#..\n.......\n#......\n.......\n......#\n.......\n..#...."),
            1
        );
    }

    #[test]
    fn examples_part2_six_squares() {
        assert_eq!(
            part2("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#"),
            6
        );
        assert_eq!(
            part2("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."),
            6
        );
    }

    #[test]
    fn examples_part2_larger() {
        assert_eq!(part2("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 5);
        assert_eq!(
            part2("#######\n#######\n#######\n#######\n#######\n#######\n#######"),
            196
        );
    }

    /// Independent cross-check: enumerate unordered tree pairs as square
    /// *diagonals*. The other two corners are the midpoint plus/minus the
    /// half-diagonal rotated 90 degrees; they must be lattice points (the
    /// two trees need the same checkerboard color) and trees. Each square
    /// is found once per diagonal, i.e. twice.
    fn squares_via_diagonals(input: &str) -> u64 {
        let grid: Vec<&[u8]> = input
            .lines()
            .filter(|l| !l.is_empty())
            .map(|l| l.as_bytes())
            .collect();
        let h = grid.len() as i32;
        let w = grid.first().map_or(0, |r| r.len()) as i32;
        let trees: Vec<(i32, i32)> = grid
            .iter()
            .enumerate()
            .flat_map(|(r, row)| {
                row.iter()
                    .enumerate()
                    .filter(|&(_, &b)| b == b'#')
                    .map(move |(c, _)| (r as i32, c as i32))
            })
            .collect();
        let is_tree = |r: i32, c: i32| -> bool {
            r >= 0 && r < h && c >= 0 && c < w && grid[r as usize][c as usize] == b'#'
        };
        let mut count = 0u64;
        for i in 0..trees.len() {
            for j in (i + 1)..trees.len() {
                let (r1, c1) = trees[i];
                let (r2, c2) = trees[j];
                if (r1 + r2 + c1 + c2) % 2 != 0 {
                    continue;
                }
                let (r3, c3) = ((r1 + r2 - (c2 - c1)) / 2, (c1 + c2 + (r2 - r1)) / 2);
                let (r4, c4) = ((r1 + r2 + (c2 - c1)) / 2, (c1 + c2 - (r2 - r1)) / 2);
                if is_tree(r3, c3) && is_tree(r4, c4) {
                    count += 1;
                }
            }
        }
        assert_eq!(count % 2, 0);
        count / 2
    }

    #[test]
    fn cross_check_diagonals() {
        for input in [
            "#...#\n.....\n.....\n.....\n#...#",
            ".#...\n....#\n.....\n#....\n...#.",
            "..#..\n.....\n#...#\n.....\n..#..",
            "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
            "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
            "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
            "#.###\n.##.#\n##.##\n.#.#.\n.##.#",
            "#######\n#######\n#######\n#######\n#######\n#######\n#######",
            "#.#.#\n.....\n#.#.#\n.....\n#.#.#",
            "#####\n#####\n#####\n#####\n#####",
            include_str!("../../inputs/day-03a.txt"),
        ] {
            assert_eq!(part2(input), squares_via_diagonals(input));
        }
    }
}