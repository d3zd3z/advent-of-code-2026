//! Day 2: robot waypoint programs.
//! Part 1: follow the program in order and total the distance travelled.
//! Part 2: rearrange the program's colors so every instruction moves the
//!         robot as far as possible (greedy), then total the distance.

use aoc::read_input;

/// The repeating waypoint color pattern; the robot starts on a red waypoint.
const COLORS: &[u8] = b"roygbv";

/// Index of a waypoint color within the pattern, or panic on unexpected input.
fn color_index(c: u8) -> usize {
    COLORS
        .iter()
        .position(|&w| w == c)
        .unwrap_or_else(|| panic!("unexpected waypoint color {}", c as char))
}

/// Distance from a waypoint of color index `from` to the *next* waypoint of
/// color index `to`. The robot never stays put, so a same-color move (a full
/// cycle) counts as 6.
fn step(from: usize, to: usize) -> u64 {
    let d = (to + 6 - from) % 6;
    if d == 0 {
        6
    } else {
        d as u64
    }
}

/// Total distance the robot travels following `program` in order (part 1).
fn total_distance(program: &str) -> u64 {
    let mut cur = 0usize; // color index of the robot's current waypoint (red)
    let mut total = 0u64;
    for &c in program.as_bytes() {
        let to = color_index(c);
        total += step(cur, to);
        cur = to;
    }
    total
}

/// Total distance when the program's colors may be rearranged so that every
/// instruction moves the robot as far as possible (part 2).
///
/// Greedy: at each step pick the available color that yields the largest move.
/// For a fixed current color each target color gives a distinct distance in
/// 1..=6, so the best choice is unique (no ties).
fn max_distance(program: &str) -> u64 {
    let mut counts = [0u64; 6];
    let mut remaining = 0u64;
    for &c in program.as_bytes() {
        counts[color_index(c)] += 1;
        remaining += 1;
    }
    let mut cur = 0usize; // start on red
    let mut total = 0u64;
    while remaining > 0 {
        let mut best_d = 0u64;
        let mut best_b = 0usize;
        for b in 0..6 {
            if counts[b] == 0 {
                continue;
            }
            let d = step(cur, b);
            if d > best_d {
                best_d = d;
                best_b = b;
            }
        }
        total += best_d;
        counts[best_b] -= 1;
        cur = best_b;
        remaining -= 1;
    }
    total
}

fn part1(input: &str) -> u64 {
    total_distance(input.trim())
}

fn part2(input: &str) -> u64 {
    max_distance(input.trim())
}

fn main() {
    let input = read_input("inputs/day-02a.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        assert_eq!(total_distance("obbvb"), 16);
        assert_eq!(total_distance("roygbv"), 11);
        assert_eq!(total_distance("vbgyor"), 30);
        assert_eq!(total_distance("vvvvvv"), 35);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(max_distance("rybryb"), 32);
        assert_eq!(max_distance("vrvbvg"), 33);
        assert_eq!(max_distance("groovyyoyo"), 55);
        assert_eq!(max_distance("roygbvroygbvroygbv"), 103);
    }
}
