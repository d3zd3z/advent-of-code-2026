fn part1(input: &str) -> u64 {
    let grid: Vec<&[u8]> = input
        .lines()
        .filter(|line| !line.is_empty())
        .map(str::as_bytes)
        .collect();

    if grid.is_empty() {
        return 0;
    }
    let width = grid[0].len();
    assert!(grid.iter().all(|row| row.len() == width), "grid is not rectangular");

    let mut squares = 0u64;
    for size in 1..grid.len().min(width) {
        for top in 0..grid.len() - size {
            let bottom = top + size;
            for left in 0..width - size {
                let right = left + size;
                if grid[top][left] == b'#'
                    && grid[top][right] == b'#'
                    && grid[bottom][left] == b'#'
                    && grid[bottom][right] == b'#'
                {
                    squares += 1;
                }
            }
        }
    }
    squares
}

fn part2(input: &str) -> u64 {
    let grid: Vec<&[u8]> = input
        .lines()
        .filter(|line| !line.is_empty())
        .map(str::as_bytes)
        .collect();

    if grid.is_empty() {
        return 0;
    }
    let width = grid[0].len();
    assert!(grid.iter().all(|row| row.len() == width), "grid is not rectangular");

    let trees: Vec<(isize, isize)> = grid
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &cell)| cell == b'#')
                .map(move |(x, _)| (x as isize, y as isize))
        })
        .collect();

    let is_tree = |x: isize, y: isize| {
        x >= 0
            && y >= 0
            && (y as usize) < grid.len()
            && (x as usize) < width
            && grid[y as usize][x as usize] == b'#'
    };

    let mut oriented_squares = 0u64;
    for &(ax, ay) in &trees {
        for &(bx, by) in &trees {
            if (ax, ay) == (bx, by) {
                continue;
            }

            // Treat a -> b as a directed side and rotate it 90 degrees.
            // Every square is found once for each of its four sides.
            let dx = bx - ax;
            let dy = by - ay;
            if is_tree(bx - dy, by + dx) && is_tree(ax - dy, ay + dx) {
                oriented_squares += 1;
            }
        }
    }

    debug_assert_eq!(oriented_squares % 4, 0);
    oriented_squares / 4
}

fn main() {
    let input = aoc::read_input("inputs/day-03a.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};

    #[test]
    fn examples() {
        let examples = [
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#..#\n.....\n.....\n.#..#\n.....", 1),
            (".....\n.....\n.##..\n.##..\n.....", 1),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1),
            ("#..#\n.##.\n.##.\n#..#", 2),
            ("#...#\n.....\n..#.#\n.....\n#.#.#", 2),
            ("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#", 2),
            (".##..\n.##.#\n.....\n#.##.\n..##.", 2),
            ("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5),
            ("#####\n#####\n#####\n#####\n#####", 30),
        ];

        for (input, expected) in examples {
            assert_eq!(part1(input), expected, "input:\n{input}");
        }
    }

    #[test]
    fn part2_examples() {
        let examples = [
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#...\n....#\n.....\n#....\n...#.", 1),
            ("..#..\n.....\n#...#\n.....\n..#..", 1),
            ("....#..\n.......\n#......\n.......\n......#\n.......\n..#....", 1),
            ("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#", 6),
            ("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..", 6),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5),
            ("#######\n#######\n#######\n#######\n#######\n#######\n#######", 196),
        ];

        for (input, expected) in examples {
            assert_eq!(part2(input), expected, "input:\n{input}");
        }
    }
}
