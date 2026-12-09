//! Day 1: multiply together the three most common IDs (part 1) or least common (part 2).

use aoc::read_input;
use std::collections::HashMap;

fn counts(input: &str) -> HashMap<u64, usize> {
    let mut counts = HashMap::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        *counts.entry(line.parse::<u64>().unwrap()).or_default() += 1;
    }
    counts
}

/// The three IDs that appear most often (part 1).
/// Ties are broken by smaller ID (as in the example, where 76 beats 78).
fn top_three(input: &str) -> Vec<u64> {
    let mut entries: Vec<(u64, usize)> = counts(input).into_iter().collect();
    // Sort by count descending, then ID ascending for deterministic ties.
    entries.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    entries.into_iter().take(3).map(|(id, _)| id).collect()
}

/// The three IDs that appear least often (part 2).
/// Ties are broken by smaller ID, for determinism.
fn bottom_three(input: &str) -> Vec<u64> {
    let mut entries: Vec<(u64, usize)> = counts(input).into_iter().collect();
    // Sort by count ascending, then ID ascending for deterministic ties.
    entries.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    entries.into_iter().take(3).map(|(id, _)| id).collect()
}

fn part1(input: &str) -> u64 {
    top_three(input).iter().product()
}

fn part2(input: &str) -> u64 {
    bottom_three(input).iter().product()
}

fn main() {
    let input = read_input("inputs/day-01a.txt");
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
        // Counts: 57×6, 43×5, 76×4, 78×3, 45×2, 55×1.
        assert_eq!(top_three(EXAMPLE), vec![57, 43, 76]);
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn example_part2() {
        // Least common: 55×1, 45×2, 78×3.
        assert_eq!(bottom_three(EXAMPLE), vec![55, 45, 78]);
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
