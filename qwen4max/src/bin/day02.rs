//! Day 2: Fulminating Farmland — waypoint robot distance, original program
//! (part 1) and greedily rearranged program (part 2).

/// Waypoint colors repeat in this order; the robot starts on a red waypoint.
const COLORS: &[u8] = b"roygbv";

/// Distance from a waypoint of color `from` to the *next* waypoint of color
/// `to` (1..=6; 6 when the colors match, since the robot must move forward).
fn step(from: usize, to: usize) -> u64 {
    let d = (to + 6 - from) % 6;
    if d == 0 { 6 } else { d as u64 }
}

fn part1(input: &str) -> u64 {
    let mut pos = 0; // index of the current waypoint color in COLORS
    let mut total = 0;
    for c in input.bytes().filter(|b| !b.is_ascii_whitespace()) {
        let target = COLORS.iter().position(|&x| x == c).expect("unknown color");
        total += step(pos, target);
        pos = target;
    }
    total
}

/// Rearrange the program greedily: always use the remaining instruction that
/// moves the robot furthest (distance 6, then 5, 4, ...).
fn part2(input: &str) -> u64 {
    let mut counts = [0u64; 6];
    let mut n = 0;
    for c in input.bytes().filter(|b| !b.is_ascii_whitespace()) {
        let idx = COLORS.iter().position(|&x| x == c).expect("unknown color");
        counts[idx] += 1;
        n += 1;
    }
    let mut pos = 0;
    let mut total = 0;
    for _ in 0..n {
        // Offsets ordered by decreasing travel distance: 0 -> 6, then 5..1.
        for offset in [0, 5, 4, 3, 2, 1] {
            let target = (pos + offset) % 6;
            if counts[target] > 0 {
                counts[target] -= 1;
                total += step(pos, target);
                pos = target;
                break;
            }
        }
    }
    total
}

fn main() {
    let input = aoc::read_input("inputs/day-02a.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_part1() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn examples_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
