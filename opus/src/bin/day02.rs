/// The repeating waypoint colour cycle, starting at red.
const COLORS: &[u8; 6] = b"roygbv";

fn color_index(c: u8) -> u64 {
    COLORS
        .iter()
        .position(|&x| x == c)
        .unwrap_or_else(|| panic!("bad colour {:?}", c as char)) as u64
}

/// Total distance travelled following the program, starting on red.
fn part1(input: &str) -> u64 {
    let mut pos = 0u64; // index within the colour cycle
    let mut total = 0u64;
    for c in input.bytes().filter(|b| !b.is_ascii_whitespace()) {
        let target = color_index(c);
        // Always move at least one step: distance in 1..=6.
        total += distance(pos, target);
        pos = target;
    }
    total
}

/// Distance from cycle index `pos` to the next waypoint with index `target`.
fn distance(pos: u64, target: u64) -> u64 {
    (target + 6 - pos - 1) % 6 + 1
}

/// Total distance when the program is rearranged greedily: at each step use
/// the remaining colour that moves the robot furthest. Distances from a given
/// position are distinct per colour, so the choice is always unique.
fn part2(input: &str) -> u64 {
    let mut counts = [0usize; 6];
    for c in input.bytes().filter(|b| !b.is_ascii_whitespace()) {
        counts[color_index(c) as usize] += 1;
    }
    let mut remaining: usize = counts.iter().sum();
    let mut pos = 0u64;
    let mut total = 0u64;
    while remaining > 0 {
        let target = (0..6u64)
            .filter(|&t| counts[t as usize] > 0)
            .max_by_key(|&t| distance(pos, t))
            .unwrap();
        total += distance(pos, target);
        counts[target as usize] -= 1;
        remaining -= 1;
        pos = target;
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
    fn examples() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn examples_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part1("rrbbyy"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part1("rvvvbg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
