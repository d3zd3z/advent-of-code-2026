//! Day 8: Word Pass — extend a seed string by, on step N, copying the N
//! letters starting at the Nth letter (1-based) in reverse order to the end.
//! Part 1 asks for the password: a slice of the extended string given by a
//! 1-based start position and a length. Part 2 adds 10^14 to the start.
//!
//! Strategy: for part 1, simulate the extension until the string covers the
//! password range (after step N the length is `seed_len + N*(N+1)/2`, so only
//! a few dozen steps are needed). For part 2 the string would be ~10^14
//! letters long, so instead resolve each password position backwards: the
//! block appended at step N is the reverse of positions `N .. 2N-1`, so a
//! letter at offset j in that block came from position `2N - j`. Each hop
//! shrinks the position from ~N^2/2 to ~2N, resolving any position in a
//! handful of hops.

/// Parse the seed and password parameters from the input.
fn parse(input: &str) -> (String, usize, usize) {
    let mut seed = None;
    let mut start = None;
    let mut len = None;
    for line in input.lines() {
        let line = line.trim();
        if let Some(v) = line.strip_prefix("Seed:") {
            seed = Some(v.trim().to_string());
        } else if let Some(v) = line.strip_prefix("Password start:") {
            start = Some(v.trim().parse().expect("bad password start"));
        } else if let Some(v) = line.strip_prefix("Password length:") {
            len = Some(v.trim().parse().expect("bad password length"));
        }
    }
    (
        seed.expect("missing seed"),
        start.expect("missing password start"),
        len.expect("missing password length"),
    )
}

/// Extend the seed until it has at least `needed` letters. On step N, the N
/// letters starting at the Nth letter (indices `N-1 .. N-1+N`) are appended
/// in reverse order.
fn extend(seed: &str, needed: usize) -> Vec<u8> {
    let mut s = seed.as_bytes().to_vec();
    let mut n = 1;
    while s.len() < needed {
        assert!(n - 1 + n <= s.len(), "copy window runs past the string");
        let chunk: Vec<u8> = s[n - 1..n - 1 + n].iter().rev().copied().collect();
        s.extend(chunk);
        n += 1;
    }
    s
}

fn part1(input: &str) -> String {
    let (seed, start, len) = parse(input);
    let s = extend(&seed, start + len - 1);
    String::from_utf8(s[start - 1..start - 1 + len].to_vec()).expect("non-ASCII password")
}

/// Smallest step count `n` such that the extended string has at least `p`
/// letters, i.e. `seed_len + n*(n+1)/2 >= p`.
fn steps_to_reach(seed_len: u64, p: u64) -> u64 {
    let target = p - seed_len;
    // Quadratic estimate, then correct for floating-point rounding.
    let mut n = (((8 * target + 1) as f64).sqrt() as u64) / 2;
    while n * (n + 1) / 2 < target {
        n += 1;
    }
    while n > 0 && (n - 1) * n / 2 >= target {
        n -= 1;
    }
    n
}

/// The letter at 1-based position `p` of the (arbitrarily long) extended
/// string, without building it. A position created at step N lies at offset
/// `j = p - L_{N-1}` in the appended block, which is the reverse of positions
/// `N .. 2N-1`; so it equals the letter at position `2N - j`, which already
/// existed before step N. Repeat until the position falls inside the seed.
fn letter_at(seed: &[u8], mut p: u64) -> u8 {
    let s = seed.len() as u64;
    while p > s {
        let n = steps_to_reach(s, p);
        let prev_len = s + (n - 1) * n / 2;
        let j = p - prev_len;
        debug_assert!(j >= 1 && j <= n);
        p = 2 * n - j;
        // The source window must have existed before step n.
        debug_assert!(p <= prev_len);
    }
    seed[(p - 1) as usize]
}

fn part2(input: &str) -> String {
    let (seed, start, len) = parse(input);
    let start = start as u64 + 100_000_000_000_000;
    let seed = seed.as_bytes();
    (0..len as u64)
        .map(|i| letter_at(seed, start + i) as char)
        .collect()
}

fn main() {
    let input = aoc::read_input("inputs/day-08a.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Seed: abcde\nPassword start: 60\nPassword length: 8\n";

    #[test]
    fn example_password() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }

    /// The full string after step 11 in the problem's diagram.
    #[test]
    fn example_extension() {
        let s = extend("abcde", 67);
        assert_eq!(
            String::from_utf8(s).unwrap(),
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
        );
    }

    #[test]
    fn example_password_part2() {
        assert_eq!(part2(EXAMPLE), "edebcaac");
    }

    /// The backward position resolver must agree with the simulated string
    /// at every position, for both the example and the real seed.
    #[test]
    fn letter_at_matches_simulation() {
        for seed in ["abcde", "abcdefgh"] {
            let s = extend(seed, 20_000);
            for (i, &b) in s.iter().enumerate() {
                assert_eq!(letter_at(seed.as_bytes(), i as u64 + 1), b, "seed {seed} pos {}", i + 1);
            }
        }
    }
}
