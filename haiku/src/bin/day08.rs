//! Day 8: Word Pass.
//!
//! Part 1: extend the seed string step by step (step N copies the N letters
//! starting at the Nth letter, reversed, to the end), then read the password
//! at the given 1-based start position and length.
//!
//! Part 2: the start position is shifted by 100000000000000, far too long to
//! build. Instead, each character is found by walking back through the steps:
//! after step N the string has length L_N = k + N(N+1)/2 (k = seed length),
//! and the letter appended at offset j within step N is the letter at 0-based
//! index 2N-2-j of the string before that step. Each hop lands much earlier.

use aoc::read_input;

/// Offset added to the password start in part 2.
const PART2_OFFSET: u64 = 100_000_000_000_000;

/// Length of the string after step `n` (for a seed of length `k`).
fn len_after(k: u64, n: u64) -> u64 {
    k + n * (n + 1) / 2
}

/// Extend `seed` until it is at least `target_len` letters long.
fn extend(seed: &str, target_len: usize) -> Vec<u8> {
    let mut s: Vec<u8> = seed.bytes().collect();
    let mut n = 1;
    while s.len() < target_len {
        // Step n: the n letters starting at the nth letter (1-based), i.e.
        // 0-based indices n-1 ..= 2n-2, copied in reverse to the end.
        let copied: Vec<u8> = s[n - 1..2 * n - 1].iter().rev().copied().collect();
        s.extend(copied);
        n += 1;
    }
    s
}

/// The letter at the 1-based position `pos` of the fully extended string,
/// found by walking back through the steps that produced it.
fn char_at(seed: &[u8], mut pos: u64) -> u8 {
    let k = seed.len() as u64;
    loop {
        if pos <= k {
            return seed[(pos - 1) as usize];
        }
        // Find the smallest n >= 1 with len_after(k, n) >= pos; that step
        // appended position pos.
        let mut n = (2.0 * (pos - k) as f64).sqrt() as u64;
        n = n.max(1);
        while n > 1 && len_after(k, n - 1) >= pos {
            n -= 1;
        }
        while len_after(k, n) < pos {
            n += 1;
        }
        let prev = len_after(k, n - 1);
        let j = pos - prev - 1; // offset within the appended block
        let src = 2 * n - 2 - j; // 0-based index of the letter copied
        pos = src + 1;
    }
}

/// Parse "key: value" lines, returning (seed, start, length).
fn parse(input: &str) -> (String, u64, usize) {
    let mut seed = None;
    let mut start = None;
    let mut len = None;
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (key, value) = line
            .split_once(':')
            .unwrap_or_else(|| panic!("bad line {line:?}"));
        let value = value.trim();
        match key.trim() {
            "Seed" => seed = Some(value.to_string()),
            "Password start" => start = Some(value.parse().expect("bad start")),
            "Password length" => len = Some(value.parse().expect("bad length")),
            other => panic!("unknown key {other:?}"),
        }
    }
    (
        seed.expect("missing seed"),
        start.expect("missing start"),
        len.expect("missing length"),
    )
}

/// Part 1 password: `length` letters starting at the 1-based position `start`.
fn password(seed: &str, start: usize, length: usize) -> String {
    let s = extend(seed, start - 1 + length);
    String::from_utf8(s[start - 1..start - 1 + length].to_vec()).unwrap()
}

/// Part 2 password: `length` letters starting at the 1-based position `start`,
/// computed without building the string.
fn password_far(seed: &str, start: u64, length: u64) -> String {
    let seed = seed.as_bytes();
    (start..start + length)
        .map(|p| char::from(char_at(seed, p)))
        .collect()
}

fn main() {
    let input = read_input("inputs/day-08a.txt");
    let (seed, start, length) = parse(&input);
    println!("part 1: {}", password(&seed, start as usize, length));
    println!(
        "part 2: {}",
        password_far(&seed, start + PART2_OFFSET, length as u64)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extend_matches_worked_example() {
        // Full string after step 11 from the puzzle text.
        let full = "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc";
        let s = extend("abcde", full.len());
        assert_eq!(String::from_utf8(s).unwrap(), full);
    }

    #[test]
    fn example_password() {
        assert_eq!(password("abcde", 60, 8), "dceacbed");
    }

    #[test]
    fn char_at_matches_brute_force() {
        let s = extend("abcde", 5000);
        for p in 1..=5000u64 {
            assert_eq!(char_at(b"abcde", p), s[(p - 1) as usize], "pos {p}");
        }
    }

    #[test]
    fn part2_example_password() {
        assert_eq!(password_far("abcde", 100_000_000_000_060, 8), "edebcaac");
    }
}
