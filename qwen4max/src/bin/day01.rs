//! Day 1: Dusty Shed — products of the three most / least common IDs.

use std::collections::HashMap;

fn counts(input: &str) -> Vec<(u64, u64)> {
    let mut counts: HashMap<u64, u64> = HashMap::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let id: u64 = line.parse().expect("invalid ID");
        *counts.entry(id).or_insert(0) += 1;
    }
    counts.into_iter().collect()
}

fn part1(input: &str) -> u64 {
    let mut by_count = counts(input);
    // Sort by frequency descending (ID descending as a deterministic tiebreak).
    by_count.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.cmp(&a.0)));
    by_count.iter().take(3).map(|(id, _)| id).product()
}

fn part2(input: &str) -> u64 {
    let mut by_count = counts(input);
    // Sort by frequency ascending (ID ascending as a deterministic tiebreak).
    by_count.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    by_count.iter().take(3).map(|(id, _)| id).product()
}

fn main() {
    let input = aoc::read_input("inputs/day-01a.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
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
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
