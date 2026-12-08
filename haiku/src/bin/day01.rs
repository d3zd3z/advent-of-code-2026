//! Day 1: Dusty Shed.
//!
//! Part 1: find the three most frequent IDs in the list and multiply them.

use std::collections::HashMap;

use aoc::read_input;

/// Count how often each ID appears, as `(id, count)` pairs sorted by ID.
fn counts(input: &str) -> Vec<(u64, usize)> {
    let mut map: HashMap<u64, usize> = HashMap::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let id: u64 = line
            .parse()
            .unwrap_or_else(|e| panic!("bad id {line:?}: {e}"));
        *map.entry(id).or_insert(0) += 1;
    }
    let mut v: Vec<(u64, usize)> = map.into_iter().collect();
    v.sort_unstable();
    v
}

/// Product of the three IDs with the highest counts (ties broken by smaller ID).
fn part1(input: &str) -> u64 {
    let mut ranked = counts(input);
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    ranked.iter().take(3).map(|&(id, _)| id).product()
}

/// Product of the three IDs with the lowest counts (ties broken by smaller ID).
fn part2(input: &str) -> u64 {
    let mut ranked = counts(input);
    ranked.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    ranked.iter().take(3).map(|&(id, _)| id).product()
}

fn main() {
    let input = read_input("inputs/day-01a.txt");
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
