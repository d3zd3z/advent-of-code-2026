use std::env;
use std::fs;

struct Params {
    seed: Vec<u8>,
    start: usize,
    len: usize,
}

fn parse(input: &str) -> Params {
    let mut seed = Vec::new();
    let mut start = 0;
    let mut len = 0;
    for line in input.lines() {
        if let Some((k, v)) = line.split_once(':') {
            let v = v.trim();
            match k.trim() {
                "Seed" => seed = v.as_bytes().to_vec(),
                "Password start" => start = v.parse().expect("start"),
                "Password length" => len = v.parse().expect("length"),
                _ => {}
            }
        }
    }
    Params { seed, start, len }
}

/// Direct simulation: extend until the string covers the password.
fn part1(input: &str) -> String {
    let p = parse(input);
    let need = p.start - 1 + p.len;
    let mut s = p.seed.clone();
    let mut n = 1;
    while s.len() < need {
        let chunk: Vec<u8> = s[n - 1..2 * n - 1].iter().rev().copied().collect();
        s.extend(chunk);
        n += 1;
    }
    String::from_utf8(s[p.start - 1..need].to_vec()).unwrap()
}

/// Letter at 0-based position `p` of the infinite string, found by tracing
/// the position back through the step that produced it until it lands in
/// the seed. Step N writes positions [L + N(N-1)/2, L + N(N+1)/2) from
/// source positions 2N-2-j, so the position shrinks roughly to its square
/// root each hop.
fn letter_at(seed: &[u8], mut p: u64) -> u8 {
    let l = seed.len() as u64;
    while p >= l {
        let q = p - l;
        // Largest N with N(N-1)/2 <= q.
        let mut n = (((2.0 * q as f64).sqrt()) as u64).max(1);
        while n * (n - 1) / 2 > q {
            n -= 1;
        }
        while (n + 1) * n / 2 <= q {
            n += 1;
        }
        let j = q - n * (n - 1) / 2;
        let src = 2 * n - 2 - j;
        assert!(src < p);
        p = src;
    }
    seed[p as usize]
}

fn password(p: &Params, start: u64) -> String {
    (0..p.len as u64)
        .map(|i| letter_at(&p.seed, start - 1 + i) as char)
        .collect()
}

fn part2(input: &str) -> String {
    let p = parse(input);
    password(&p, p.start as u64 + 100_000_000_000_000)
}

fn main() {
    let path = env::args().nth(1).expect("usage: day08 <input>");
    let input = fs::read_to_string(path).expect("read input");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "Seed: abcde\nPassword start: 60\nPassword length: 8\n";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EX), "dceacbed");
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EX), "edebcaac");
    }

    #[test]
    fn lookup_matches_simulation() {
        let p = parse(EX);
        assert_eq!(password(&p, p.start as u64), part1(EX));
    }
}
