//! Day 2: Fulminating Farmland
//!
//! Waypoints repeat in the cycle `roygbv`. The robot starts on a red waypoint
//! and each instruction moves it to the very next waypoint of that color.

/// Color index of a waypoint letter: r=0, o=1, y=2, g=3, b=4, v=5.
fn color_index(c: char) -> u64 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("invalid waypoint color: {c:?}"),
    }
}

/// Total distance traveled by the robot running `program`.
fn part1(program: &str) -> u64 {
    let mut pos: u64 = 0; // start at a red waypoint (index 0 in the cycle)
    let mut total: u64 = 0;
    for c in program.chars().filter(|c| !c.is_whitespace()) {
        let target = color_index(c);
        let current = pos % 6;
        // Steps forward to the next waypoint of the target color (1..=6).
        let dist = match (target + 6 - current) % 6 {
            0 => 6,
            d => d,
        };
        pos += dist;
        total += dist;
    }
    total
}

/// Total distance if the program's instructions are rearranged greedily:
/// at each step, use a remaining instruction that moves the robot furthest.
fn part2(program: &str) -> u64 {
    let mut counts = [0u64; 6];
    for c in program.chars().filter(|c| !c.is_whitespace()) {
        counts[color_index(c) as usize] += 1;
    }
    let mut k: u64 = 0; // current waypoint color index; start at red
    let mut total: u64 = 0;
    loop {
        // Try target colors in order of decreasing distance from k:
        // k itself (6 steps), then k-1 (5 steps), ..., k-5 (1 step).
        let mut next = None;
        for back in 0..6u64 {
            let t = (k + 6 - back) % 6;
            if counts[t as usize] > 0 {
                next = Some(t);
                break;
            }
        }
        match next {
            Some(t) => {
                counts[t as usize] -= 1;
                total += match (t + 6 - k) % 6 {
                    0 => 6,
                    d => d,
                };
                k = t;
            }
            None => break, // no instructions left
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
    fn worked_example() {
        assert_eq!(part1("obbvb"), 16);
    }

    #[test]
    fn more_examples() {
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
