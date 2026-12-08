use std::{env, fs};

fn parse(s: &str) -> Vec<Vec<bool>> {
    s.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().bytes().map(|b| b == b'#').collect())
        .collect()
}

/// Count axis-aligned squares whose four corners are all trees.
fn part1(g: &[Vec<bool>]) -> u64 {
    let h = g.len();
    let mut n = 0;
    for r in 0..h {
        let w = g[r].len();
        for c in 0..w {
            if !g[r][c] {
                continue;
            }
            let mut s = 1;
            while r + s < h && c + s < w {
                if g[r][c + s] && g[r + s][c] && g[r + s][c + s] {
                    n += 1;
                }
                s += 1;
            }
        }
    }
    n
}

/// Count squares at any rotation. Every ordered pair of trees is taken as a
/// directed edge with the square lying to one side; each square is then
/// found once per edge, i.e. four times.
fn part2(g: &[Vec<bool>]) -> u64 {
    let mut trees = Vec::new();
    for (r, row) in g.iter().enumerate() {
        for (c, &t) in row.iter().enumerate() {
            if t {
                trees.push((r as i64, c as i64));
            }
        }
    }
    let at = |r: i64, c: i64| {
        r >= 0 && c >= 0 && (r as usize) < g.len() && (c as usize) < g[r as usize].len()
            && g[r as usize][c as usize]
    };
    let mut n = 0u64;
    for &(r1, c1) in &trees {
        for &(r2, c2) in &trees {
            if (r1, c1) == (r2, c2) {
                continue;
            }
            let (dr, dc) = (r2 - r1, c2 - c1);
            if at(r1 - dc, c1 + dr) && at(r2 - dc, c2 + dr) {
                n += 1;
            }
        }
    }
    n / 4
}

fn main() {
    let path = env::args().nth(1).expect("usage: day03 <input>");
    let g = parse(&fs::read_to_string(path).expect("read input"));
    println!("Part 1: {}", part1(&g));
    println!("Part 2: {}", part2(&g));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let cases: &[(&str, u64)] = &[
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
        for (s, want) in cases {
            assert_eq!(part1(&parse(s)), *want, "map:\n{s}");
        }
    }

    #[test]
    fn examples_part2() {
        let cases: &[(&str, u64)] = &[
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#...\n....#\n.....\n#....\n...#.", 1),
            ("..#..\n.....\n#...#\n.....\n..#..", 1),
            ("....#..\n.......\n#......\n.......\n......#\n.......\n..#....", 1),
            ("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#", 6),
            ("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..", 6),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5),
            (&"#######\n".repeat(7), 196),
        ];
        for (s, want) in cases {
            assert_eq!(part2(&parse(s)), *want, "map:\n{s}");
        }
    }
}
