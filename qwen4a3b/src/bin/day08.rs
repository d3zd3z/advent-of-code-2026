//! Day 8: Word Pass.
//! Part 1: extend the seed into a long string: on step N (N = 1, 2, 3, ...)
//! take the N letters starting from the Nth letter of the current string and
//! append them in reverse order to the end. Stop once the string is long
//! enough to contain the password, then read `length` letters starting at
//! the 1-based `start` position.
//! Part 2: add 100000000000000 to the start position. The extended string is
//! now ~10^14 letters long, far too big to materialize, so individual letters
//! are found by recursive descent: position `i` (0-based) was appended by the
//! step `K` that first made the string longer than `i`; that step reversed
//! the window `s[K-1 .. 2K-1]` of the previous string, so the letter equals
//! the previous string's letter at `2K-2-o`, where `o = i - L_{K-1}` is the
//! offset inside the appended chunk. The position shrinks from ~i to ~sqrt(2i)
//! each descent, reaching the seed in a few steps.

use aoc::read_input;

const PART2_OFFSET: u128 = 100_000_000_000_000;

struct Params {
    seed: String,
    /// 1-based position of the password's first letter.
    start: usize,
    length: usize,
}

fn parse_input(input: &str) -> Params {
    let mut seed = None;
    let mut start = None;
    let mut length = None;
    for line in input.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("Seed:") {
            seed = Some(rest.trim().to_string());
        } else if let Some(rest) = line.strip_prefix("Password start:") {
            start = Some(rest.trim().parse().expect("password start number"));
        } else if let Some(rest) = line.strip_prefix("Password length:") {
            length = Some(rest.trim().parse().expect("password length number"));
        }
    }
    Params {
        seed: seed.expect("Seed line"),
        start: start.expect("Password start line"),
        length: length.expect("Password length line"),
    }
}

/// Extend the seed until it is long enough to contain the password, then
/// return the password.
fn password(params: &Params) -> String {
    let mut s: Vec<u8> = params.seed.clone().into_bytes();
    let need = params.start + params.length;
    let mut n = 1usize; // current step number
    while s.len() < need {
        // Step n: the n letters starting from the nth letter, reversed.
        let from = n - 1;
        let to = from + n;
        assert!(to <= s.len(), "step {n} runs past the end of the string");
        let chunk: Vec<u8> = s[from..to].iter().rev().copied().collect();
        s.extend(chunk);
        n += 1;
    }
    let start = params.start - 1; // to 0-based
    String::from_utf8(s[start..start + params.length].to_vec()).expect("password is letters")
}

/// The smallest step number K >= 1 whose appended chunk makes the string
/// longer than `seed_len + m` letters, i.e. the least K with K(K+1)/2 > m.
fn smallest_k(m: u128) -> u128 {
    let mut hi = 1u128;
    while hi * (hi + 1) / 2 <= m {
        hi *= 2;
    }
    let mut lo = 1;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if mid * (mid + 1) / 2 > m {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    lo
}

/// The letter at 0-based position `i` of the (infinitely extendable) string
/// grown from `seed`, found by recursive descent without building it.
fn char_at(seed: &[u8], i: u128) -> u8 {
    let n0 = seed.len() as u128;
    let mut i = i;
    while i >= n0 {
        // The string after step K-1 has n0 + (K-1)K/2 letters; find the step
        // K that first extended the string past position i.
        let k = smallest_k(i - n0);
        let l_prev = n0 + (k - 1) * k / 2; // length before step K
        let o = i - l_prev; // offset inside the chunk appended by step K
        // Step K appended the reverse of seed-string[K-1 .. 2K-1]; the letter
        // at offset o of that reversed chunk sits at 2K-2-o before the step.
        i = 2 * k - 2 - o;
    }
    seed[i as usize]
}

fn part1(input: &str) -> String {
    password(&parse_input(input))
}

fn part2(input: &str) -> String {
    let params = parse_input(input);
    let seed: Vec<u8> = params.seed.clone().into_bytes();
    let start = params.start as u128 + PART2_OFFSET; // 1-based
    (0..params.length as u128)
        .map(|off| char_at(&seed, start - 1 + off) as char)
        .collect()
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[test]
fn part1_example() {
    let example = "\
Seed: abcde
Password start: 60
Password length: 8";
    assert_eq!(part1(example), "dceacbed");
}

/// The recursive letter lookup must agree with the brute-force string for
/// every position of a moderately long extension.
#[test]
fn char_at_matches_brute_force() {
    let seed = b"abcde";
    let mut s: Vec<u8> = seed.to_vec();
    let mut n = 1usize;
    while s.len() < 20_000 {
        let chunk: Vec<u8> = s[n - 1..2 * n - 1].iter().rev().copied().collect();
        s.extend(chunk);
        n += 1;
    }
    for (i, &c) in s.iter().enumerate() {
        assert_eq!(char_at(seed, i as u128), c, "mismatch at position {i}");
    }
}

/// char_at on the part-1 example's positions must agree with part 1.
#[test]
fn char_at_matches_part1_example() {
    let seed = b"abcde";
    let got: String = (60..68).map(|p| char_at(seed, p - 1) as char).collect();
    assert_eq!(got, "dceacbed");
}

#[test]
fn part2_example() {
    let example = "\
Seed: abcde
Password start: 60
Password length: 8";
    assert_eq!(part2(example), "edebcaac");
}

/// An independently written second implementation (String + push_str,
/// chars-based) used to cross-check the primary one.
#[allow(dead_code)] // only used by the cross-check test
fn password_alt(params: &Params) -> String {
    let mut s = params.seed.clone();
    let mut n = 1usize; // step number
    while s.len() < params.start + params.length {
        let chars: Vec<char> = s.chars().collect();
        let chunk: String = chars[n - 1..2 * n - 1].iter().rev().collect();
        s.push_str(&chunk);
        n += 1;
    }
    s.chars().skip(params.start - 1).take(params.length).collect()
}

#[test]
fn real_input_matches_alt_implementation() {
    let Ok(input) = std::fs::read_to_string("inputs/day-08a.txt") else {
        eprintln!("skipping: inputs/day-08a.txt not found");
        return;
    };
    let params = parse_input(&input);
    assert_eq!(password(&params), password_alt(&params));
}

fn main() {
    let input = read_input("inputs/day-08a.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
