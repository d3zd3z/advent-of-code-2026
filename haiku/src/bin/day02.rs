//! Day 2: Fulminating Farmland.
//!
//! Part 1: the robot starts at a red waypoint on a repeating `roygbv` cycle and
//! walks to the next waypoint of each instructed colour; sum the distances.
//!
//! Part 2: the instructions may be rearranged. At each move the robot takes the
//! remaining instruction that moves it furthest; sum the distances.

use aoc::read_input;

const CYCLE: &[u8] = b"roygbv";

/// Index in `CYCLE` of each instruction byte in the input.
fn colour_indices(input: &str) -> Vec<usize> {
    input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .map(|c| {
            CYCLE
                .iter()
                .position(|&w| w == c)
                .unwrap_or_else(|| panic!("unknown colour {:?}", c as char))
        })
        .collect()
}

/// Forward distance from `pos` to the next waypoint of colour `target`;
/// a waypoint of the same colour is a full cycle away.
fn distance(pos: usize, target: usize) -> usize {
    let n = CYCLE.len();
    match (target + n - pos) % n {
        0 => n,
        d => d,
    }
}

/// Total distance travelled by the robot for the given program.
fn part1(input: &str) -> u64 {
    let n = CYCLE.len();
    let mut pos: usize = 0; // index into the cycle, modulo n
    let mut total: u64 = 0;
    for target in colour_indices(input) {
        let d = distance(pos, target);
        total += d as u64;
        pos = (pos + d) % n;
    }
    total
}

/// Total distance when the instructions are rearranged so that each move is
/// the furthest available one. Distances from a given position to the six
/// colours are all distinct (1..=6), so the greedy choice is unambiguous.
fn part2(input: &str) -> u64 {
    let n = CYCLE.len();
    let mut counts = [0usize; 6];
    for target in colour_indices(input) {
        counts[target] += 1;
    }
    let mut pos: usize = 0;
    let mut total: u64 = 0;
    for _ in 0..colour_indices(input).len() {
        // Try the furthest distance first; the colour at that distance is
        // `(pos + k) % n`.
        let k = (1..=n)
            .rev()
            .find(|&k| counts[(pos + k) % n] > 0)
            .expect("instructions remain");
        let target = (pos + k) % n;
        counts[target] -= 1;
        total += k as u64;
        pos = target;
    }
    total
}

fn main() {
    let input = read_input("inputs/day-02a.txt");
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
