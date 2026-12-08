use std::{env, fs};

/// Total distance travelled following `program`, starting on a red waypoint.
fn part1(program: &str) -> u64 {
    let mut pos = 0u64; // index into "roygbv"
    let mut total = 0u64;
    for c in program.chars().filter(|c| !c.is_whitespace()) {
        let target = "roygbv".find(c).unwrap_or_else(|| panic!("bad colour {c:?}")) as u64;
        let d = (target + 6 - pos) % 6;
        total += if d == 0 { 6 } else { d };
        pos = target;
    }
    total
}

/// Greedy rearrangement: always use the remaining instruction that moves the
/// robot furthest. Distances to distinct colours differ, so there are no ties.
fn part2(program: &str) -> u64 {
    let mut counts = [0u64; 6];
    for c in program.chars().filter(|c| !c.is_whitespace()) {
        counts["roygbv".find(c).unwrap_or_else(|| panic!("bad colour {c:?}"))] += 1;
    }
    let mut pos = 0usize;
    let mut total = 0u64;
    loop {
        // Try distance 6 (same colour) down to 1.
        let Some(d) = (1..=6).rev().find(|d| counts[(pos + d) % 6] > 0) else {
            break;
        };
        pos = (pos + d) % 6;
        counts[pos] -= 1;
        total += d as u64;
    }
    total
}

fn main() {
    let path = env::args().nth(1).expect("usage: day02 <input>");
    let input = fs::read_to_string(path).expect("read input");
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
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
