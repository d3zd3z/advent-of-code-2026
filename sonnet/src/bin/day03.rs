fn part1(input: &str) -> u64 {
    let g: Vec<&[u8]> = input.lines().filter(|l| !l.is_empty()).map(|l| l.as_bytes()).collect();
    let h = g.len();
    let mut total = 0;
    for r in 0..h {
        let w = g[r].len();
        for c1 in 0..w {
            if g[r][c1] != b'#' {
                continue;
            }
            for c2 in c1 + 1..w {
                let d = c2 - c1;
                if g[r][c2] == b'#' && r + d < h && g[r + d][c1] == b'#' && g[r + d][c2] == b'#' {
                    total += 1;
                }
            }
        }
    }
    total
}

fn part2(input: &str) -> u64 {
    let g: Vec<&[u8]> = input.lines().filter(|l| !l.is_empty()).map(|l| l.as_bytes()).collect();
    let h = g.len() as i64;
    let w = g[0].len() as i64;
    let tree = |r: i64, c: i64| r >= 0 && c >= 0 && r < h && c < w && g[r as usize][c as usize] == b'#';
    let mut pts = vec![];
    for r in 0..h {
        for c in 0..w {
            if tree(r, c) {
                pts.push((r, c));
            }
        }
    }
    // Each square is found once per directed edge in one rotation direction: 4 times.
    let mut total = 0;
    for &(r1, c1) in &pts {
        for &(r2, c2) in &pts {
            if (r1, c1) == (r2, c2) {
                continue;
            }
            let (dr, dc) = (r2 - r1, c2 - c1);
            // rotate 90 degrees: (dr,dc) -> (-dc,dr)
            if tree(r1 - dc, c1 + dr) && tree(r2 - dc, c2 + dr) {
                total += 1;
            }
        }
    }
    total / 4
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
    fn examples() {
        assert_eq!(part1("#.#.#\n.....\n#.#.#\n.....\n#.#.#\n"), 5);
        assert_eq!(part1("#####\n#####\n#####\n#####\n#####\n"), 30);
        assert_eq!(part1("#..#\n.##.\n.##.\n#..#\n"), 2);
        assert_eq!(part1("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n"), 1);
        assert_eq!(part2("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n"), 5);
        assert_eq!(part2(&"#######\n".repeat(7)), 196);
        assert_eq!(part2("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n"), 6);
        assert_eq!(part2(".#...\n....#\n.....\n#....\n...#.\n"), 1);
    }
}
