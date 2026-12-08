use std::{env, fs};

/// Smallest period p such that all known colors at positions congruent mod p agree.
fn min_instructions(code: &[u8]) -> usize {
    let n = code.len();
    'p: for p in 1..n {
        let mut slot = vec![b'?'; p];
        for (i, &c) in code.iter().enumerate() {
            if c == b'?' {
                continue;
            }
            let s = &mut slot[i % p];
            if *s == b'?' {
                *s = c;
            } else if *s != c {
                continue 'p;
            }
        }
        return p;
    }
    n
}

fn part1(input: &str) -> usize {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| min_instructions(l.as_bytes()))
        .sum()
}

fn part2(input: &str) -> usize {
    let joined: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    min_instructions(&joined)
}

fn main() {
    let path = env::args().nth(1).expect("usage: day04 <input>");
    let input = fs::read_to_string(path).expect("read input");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n";

    const EXAMPLE2: &str = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r\n";

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE2), 16);
    }

    #[test]
    fn example_part1() {
        let v: Vec<usize> = EXAMPLE.lines().map(|l| min_instructions(l.as_bytes())).collect();
        assert_eq!(v, vec![3, 2, 5, 4, 1, 1]);
        assert_eq!(part1(EXAMPLE), 16);
    }
}
