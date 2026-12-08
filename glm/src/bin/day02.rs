//! Day 2: Fulminating Farmland
//!
//! The input is the robot's program: a long string of waypoint colors
//! (`r`, `o`, `y`, `g`, `b`, `v`). The waypoints repeat in that order and the
//! robot starts at a red waypoint; each instruction sends it forward to the
//! very next waypoint of the given color.
//!
//! Part 1 asks how far the robot travels if it follows the program as given.
//! Part 2 asks how far it travels if the instructions are rearranged with the
//! Elves' trick: every move uses the remaining instruction that carries the
//! robot furthest.

use aoc::read_input;

/// The waypoint colors in the order in which they repeat along the track.
const COLORS: [u8; 6] = *b"roygbv";

/// A waypoint color, identified by its index in the repeating pattern.
type Color = usize;

/// Parse the program into colors. Surrounding whitespace is ignored; any
/// other character that is not a waypoint color is an error.
fn parse_program(input: &str) -> Vec<Color> {
    input
        .trim()
        .bytes()
        .map(|b| color_index(b))
        .collect()
}

/// The index of a waypoint color in the repeating pattern.
fn color_index(b: u8) -> Color {
    COLORS
        .iter()
        .position(|&c| c == b)
        .unwrap_or_else(|| panic!("invalid waypoint color {:?}", b as char))
}

/// Distance from a waypoint of color `from` to the very next waypoint of
/// color `to`. It is always between 1 and the pattern length (6): the robot
/// has to go a full period around the pattern to reach the next waypoint of
/// the same color.
fn distance(from: Color, to: Color) -> u64 {
    let n = COLORS.len();
    (1..=n)
        .find(|&d| (from + d) % n == to)
        .expect("the next waypoint of any color is one period away at most") as u64
}

/// Total distance traveled by a robot that starts on a red waypoint and
/// follows `program`.
fn travel(program: &[Color]) -> u64 {
    let mut current = color_index(b'r');
    let mut total = 0;
    for &next in program {
        total += distance(current, next);
        current = next;
    }
    total
}

/// Part 1: the distance traveled by the program as written.
fn part1(program: &[Color]) -> u64 {
    travel(program)
}

/// Rearrange the program with the Elves' trick: whenever the robot is about
/// to move, use the remaining instruction that carries it furthest.
fn rearrange(program: &[Color]) -> Vec<Color> {
    // How many instructions of each color are still unused.
    let mut remaining = [0usize; COLORS.len()];
    for &c in program {
        remaining[c] += 1;
    }

    let mut order = Vec::with_capacity(program.len());
    let mut current = color_index(b'r');
    for _ in 0..program.len() {
        // The distances from one waypoint to the six colors are all
        // different, so there is always a single best instruction.
        let best = (0..COLORS.len())
            .filter(|&c| remaining[c] > 0)
            .max_by_key(|&c| distance(current, c))
            .expect("an instruction remains for every step");
        remaining[best] -= 1;
        current = best;
        order.push(best);
    }
    order
}

/// Part 2: the distance traveled by the rearranged program.
fn part2(program: &[Color]) -> u64 {
    travel(&rearrange(program))
}

fn main() {
    let input = read_input("inputs/day-02a.txt");
    let program = parse_program(&input);

    // Log how many instructions there are of each color.
    let mut counts = [0usize; COLORS.len()];
    for &c in &program {
        counts[c] += 1;
    }
    eprintln!("program length: {}", program.len());
    for (i, &count) in counts.iter().enumerate() {
        eprintln!("  {}: {}", COLORS[i] as char, count);
    }

    println!("Part 1: {}", part1(&program));
    println!("Part 2: {}", part2(&program));
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Color = 0; // index of `r` in COLORS

    fn check(program: &str, expected: u64) {
        assert_eq!(part1(&parse_program(program)), expected);
    }

    fn check_part2(program: &str, expected: u64) {
        assert_eq!(part2(&parse_program(program)), expected);
    }

    /// Every program of `len` instructions, as vectors of color indices.
    fn programs_of_length(len: usize) -> impl Iterator<Item = Vec<Color>> {
        let n = COLORS.len();
        (0..n.pow(len as u32)).map(move |k| {
            (0..len)
                .map(|i| (k / n.pow(i as u32)) % n)
                .collect()
        })
    }

    /// Advance `a` to its next distinct permutation (in lexicographic
    /// order); returns false when `a` is already the last one.
    fn next_permutation(a: &mut [Color]) -> bool {
        // Find the last position where the tail stops decreasing.
        let mut i = a.len();
        while i > 1 && a[i - 2] >= a[i - 1] {
            i -= 1;
        }
        if i <= 1 {
            return false;
        }
        // Swap that element with the smallest larger one in the tail, then
        // put the tail in increasing order.
        let mut j = a.len() - 1;
        while a[j] <= a[i - 2] {
            j -= 1;
        }
        a.swap(i - 2, j);
        a[i - 1..].reverse();
        true
    }

    #[test]
    fn example_walkthrough() {
        // The step-by-step example: distances 1, 3, 6, 1, 5.
        check("obbvb", 16);
    }

    #[test]
    fn example_one_period() {
        check("roygbv", 11);
    }

    #[test]
    fn example_reverse_order() {
        check("vbgyor", 30);
    }

    #[test]
    fn example_same_color() {
        check("vvvvvv", 35);
    }

    #[test]
    fn each_step_matches_problem_statement() {
        // From a red waypoint: orange is 1 ahead, the next red is 6 ahead.
        assert_eq!(distance(color_index(b'r'), color_index(b'o')), 1);
        assert_eq!(distance(color_index(b'r'), color_index(b'r')), 6);
        assert_eq!(
            (0..6).map(|c| distance(c, c)).collect::<Vec<_>>(),
            vec![6u64; 6]
        );
    }

    #[test]
    fn surrounding_whitespace_is_ignored() {
        check("  obbvb\n", 16);
    }

    #[test]
    #[should_panic(expected = "invalid waypoint color")]
    fn unknown_color_is_rejected() {
        // `x` is not one of the six waypoint colors.
        parse_program("roxb");
    }

    #[test]
    fn example_rearranged_step_by_step() {
        assert_eq!(rearrange(&parse_program("rybryb")), parse_program("rrbbyy"));
        check_part2("rybryb", 32);
    }

    #[test]
    fn example_rearranged_vrvbvg() {
        assert_eq!(rearrange(&parse_program("vrvbvg")), parse_program("rvvvbg"));
        check_part2("vrvbvg", 33);
    }

    #[test]
    fn example_rearranged_longer() {
        check_part2("groovyyoyo", 55);
        check_part2("roygbvroygbvroygbv", 103);
    }

    #[test]
    fn elves_trick_is_the_best_rearrangement() {
        // For every program of up to five instructions, try every distinct
        // rearrangement: none may get the robot further than the trick.
        for len in 1..=5 {
            for program in programs_of_length(len) {
                let trick = part2(&program);
                assert!(travel(&program) <= trick, "{program:?}");

                let mut order = program.clone();
                order.sort_unstable();
                loop {
                    assert!(travel(&order) <= trick, "{program:?} -> {order:?}");
                    if !next_permutation(&mut order) {
                        break;
                    }
                }
            }
        }
    }

    #[test]
    fn elves_trick_matches_closed_form() {
        // The trick uses every instruction for a distance of 6, except for
        // one jump up to the highest color present and the steps back down
        // to the lowest non-red color `m`, where the trip ends. Each move
        // short of 6 is a "loss", and those losses add up to 6 - m, so the
        // total is 6n - 6 + m (or 6n for an all-red program).
        for len in 1..=5 {
            for program in programs_of_length(len) {
                let lowest_non_red = program.iter().copied().filter(|&c| c != RED).min();
                let all_six = 6 * len as u64;
                let expected = match lowest_non_red {
                    Some(m) => all_six - 6 + m as u64,
                    None => all_six,
                };
                assert_eq!(part2(&program), expected, "{program:?}");
            }
        }
    }
}
