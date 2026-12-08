/// Parse the map into rows of booleans (true = tree). Rows may be ragged;
/// out-of-range positions are treated as ground.
fn parse(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| l.bytes().map(|b| b == b'#').collect())
        .collect()
}

fn tree(grid: &[Vec<bool>], r: usize, c: usize) -> bool {
    grid.get(r).and_then(|row| row.get(c)).copied().unwrap_or(false)
}

/// Count grid-aligned squares (side >= 1) whose four corners are all trees.
fn part1(input: &str) -> u64 {
    let grid = parse(input);
    let rows = grid.len();
    let cols = grid.iter().map(Vec::len).max().unwrap_or(0);
    let mut count = 0;
    for r in 0..rows {
        for c in 0..cols {
            if !tree(&grid, r, c) {
                continue;
            }
            for d in 1..rows.min(cols) {
                if r + d >= rows || c + d >= cols {
                    break;
                }
                if tree(&grid, r, c + d) && tree(&grid, r + d, c) && tree(&grid, r + d, c + d) {
                    count += 1;
                }
            }
        }
    }
    count
}

/// Count squares at any rotation whose four corners are all trees.
///
/// Every lattice square has exactly one edge vector (dx, dy) with dx >= 1 and
/// dy >= 0 (the four edge directions are 90-degree rotations of each other).
/// So enumerate ordered tree pairs (p, q) with q - p in that quadrant and
/// check the other two corners, p + rot(v) and q + rot(v), where
/// rot(dx, dy) = (-dy, dx).
fn part2(input: &str) -> u64 {
    let grid = parse(input);
    let at = |x: i64, y: i64| x >= 0 && y >= 0 && tree(&grid, y as usize, x as usize);
    let trees: Vec<(i64, i64)> = grid
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &t)| t)
                .map(move |(x, _)| (x as i64, y as i64))
        })
        .collect();
    let mut count = 0;
    for &(px, py) in &trees {
        for &(qx, qy) in &trees {
            let (dx, dy) = (qx - px, qy - py);
            if dx < 1 || dy < 0 {
                continue;
            }
            if at(px - dy, py + dx) && at(qx - dy, qy + dx) {
                count += 1;
            }
        }
    }
    count
}

fn main() {
    let input = aoc::read_input("inputs/day-03a.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE: &[&str] = &[
        "#...#\n.....\n.....\n.....\n#...#\n",
        ".#..#\n.....\n.....\n.#..#\n.....\n",
        ".....\n.....\n.##..\n.##..\n.....\n",
        "#.###\n.##.#\n##.##\n.#.#.\n.##.#\n",
    ];

    const TWO: &[&str] = &[
        "#..#\n.##.\n.##.\n#..#\n",
        "#...#\n.....\n..#.#\n.....\n#.#.#\n",
        "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n",
        ".##..\n.##.#\n.....\n#.##.\n..##.\n",
    ];

    #[test]
    fn examples() {
        for m in ONE {
            assert_eq!(part1(m), 1, "{m}");
        }
        for m in TWO {
            assert_eq!(part1(m), 2, "{m}");
        }
        assert_eq!(part1("#.#.#\n.....\n#.#.#\n.....\n#.#.#\n"), 5);
        assert_eq!(part1("#####\n#####\n#####\n#####\n#####\n"), 30);
    }

    #[test]
    fn examples_part2() {
        let one = [
            "#...#\n.....\n.....\n.....\n#...#\n",
            ".#...\n....#\n.....\n#....\n...#.\n",
            "..#..\n.....\n#...#\n.....\n..#..\n",
            "....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n",
        ];
        for m in one {
            assert_eq!(part2(m), 1, "{m}");
        }
        let six = [
            "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n",
            "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n",
        ];
        for m in six {
            assert_eq!(part2(m), 6, "{m}");
        }
        assert_eq!(part2("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n"), 5);
        assert_eq!(part2(&"#######\n".repeat(7)), 196);
    }
}
