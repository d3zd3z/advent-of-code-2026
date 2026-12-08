use std::fs;

fn parse(input: &str) -> (Vec<u8>, usize, usize) {
    let mut seed = Vec::new();
    let mut start = 0;
    let mut len = 0;
    for line in input.lines() {
        let Some((k, v)) = line.split_once(':') else { continue };
        let v = v.trim();
        match k.trim() {
            "Seed" => seed = v.as_bytes().to_vec(),
            "Password start" => start = v.parse().unwrap(),
            "Password length" => len = v.parse().unwrap(),
            _ => {}
        }
    }
    (seed, start, len)
}

fn part1(input: &str) -> String {
    let (mut s, start, len) = parse(input);
    let need = start - 1 + len;
    let mut n = 1;
    while s.len() < need {
        let chunk: Vec<u8> = s[n - 1..n - 1 + n].iter().rev().copied().collect();
        s.extend(chunk);
        n += 1;
    }
    String::from_utf8(s[start - 1..start - 1 + len].to_vec()).unwrap()
}

/// Character at 0-indexed position `p` of the infinitely extended string.
/// Step N appends a block of N letters at positions [L(N-1), L(N-1)+N),
/// where L(N) = seed_len + N(N+1)/2; block offset k copies position 2N-2-k.
fn char_at(seed: &[u8], mut p: u64) -> u8 {
    let s = seed.len() as u64;
    let len_after = |n: u64| s + n * (n + 1) / 2;
    while p >= s {
        // smallest N with len_after(N) > p
        let x = p - s;
        let mut n = (((2 * x) as f64).sqrt() as u64).saturating_sub(2).max(1);
        while len_after(n) <= p {
            n += 1;
        }
        while n > 1 && len_after(n - 1) > p {
            n -= 1;
        }
        let k = p - len_after(n - 1);
        p = 2 * n - 2 - k;
    }
    seed[p as usize]
}

fn password(input: &str, offset: u64) -> String {
    let (seed, start, len) = parse(input);
    let base = start as u64 + offset - 1;
    (0..len as u64)
        .map(|i| char_at(&seed, base + i) as char)
        .collect()
}

fn part2(input: &str) -> String {
    password(input, 100_000_000_000_000)
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or("inputs/day-08a.txt".into());
    let input = fs::read_to_string(path).unwrap();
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
        assert_eq!(password(EX, 0), "dceacbed");
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EX), "edebcaac");
    }

    #[test]
    fn recursive_matches_brute() {
        let input = "Seed: abcdefgh\nPassword start: 1\nPassword length: 5000\n";
        assert_eq!(part1(input), password(input, 0));
    }
}
