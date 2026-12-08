//! Day 1: Dusty Shed
//!
//! The input is a list of container IDs (one integer per line). Part 1 asks
//! for the product of the three IDs that appear most often; part 2 asks for
//! the product of the three IDs that appear least often.

use std::collections::HashMap;

use aoc::read_input;

/// Parse the list of container IDs (whitespace-separated integers).
fn parse_ids(input: &str) -> Vec<u64> {
    input
        .split_ascii_whitespace()
        .map(|tok| tok.parse().expect("invalid ID"))
        .collect()
}

/// Count how often each ID appears in the list.
fn count_ids(ids: &[u64]) -> HashMap<u64, usize> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for &id in ids {
        *counts.entry(id).or_default() += 1;
    }
    counts
}

/// Return `(id, count)` pairs for every ID in the list, ordered by count
/// (least common first if `ascending`, most common first otherwise). Ties
/// are broken by ascending ID so the ordering is deterministic.
fn by_count(ids: &[u64], ascending: bool) -> Vec<(u64, usize)> {
    let mut freqs: Vec<(u64, usize)> = count_ids(ids).into_iter().collect();
    freqs.sort_by(|a, b| {
        let by_count = if ascending {
            a.1.cmp(&b.1)
        } else {
            b.1.cmp(&a.1)
        };
        by_count.then_with(|| a.0.cmp(&b.0))
    });
    freqs
}

/// Multiply together the first `n` IDs of `freqs`.
fn product_of(freqs: &[(u64, usize)], n: usize) -> u64 {
    freqs.iter().take(n).map(|&(id, _)| id).product()
}

/// Part 1: multiply together the three IDs which appear most often.
fn part1(ids: &[u64]) -> u64 {
    product_of(&by_count(ids, false), 3)
}

/// Part 2: multiply together the three IDs which appear least often.
fn part2(ids: &[u64]) -> u64 {
    product_of(&by_count(ids, true), 3)
}

fn main() {
    let input = read_input("inputs/day-01a.txt");
    let ids = parse_ids(&input);

    // Log the IDs at both ends of the frequency ranking to stderr so the
    // chosen ones can be checked for ties.
    let most = by_count(&ids, false);
    let least = by_count(&ids, true);
    eprintln!("most common: {:?}", &most[..most.len().min(6)]);
    eprintln!("least common: {:?}", &least[..least.len().min(6)]);

    println!("Part 1: {}", part1(&ids));
    println!("Part 2: {}", part2(&ids));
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
    fn example_most_common() {
        let ids = parse_ids(EXAMPLE);
        assert_eq!(
            by_count(&ids, false),
            vec![(57, 6), (43, 5), (76, 4), (78, 3), (45, 2), (55, 1)]
        );
    }

    #[test]
    fn example_least_common() {
        let ids = parse_ids(EXAMPLE);
        assert_eq!(
            by_count(&ids, true),
            vec![(55, 1), (45, 2), (78, 3), (76, 4), (43, 5), (57, 6)]
        );
    }

    #[test]
    fn example_part1() {
        let ids = parse_ids(EXAMPLE);
        assert_eq!(part1(&ids), 186276);
    }

    #[test]
    fn example_part2() {
        let ids = parse_ids(EXAMPLE);
        assert_eq!(part2(&ids), 193050);
    }

    #[test]
    fn ordering_is_total() {
        // Ties on count must still produce a deterministic order (by ID).
        let ids = parse_ids("9 1 9 5 5 1");
        assert_eq!(by_count(&ids, true), vec![(1, 2), (5, 2), (9, 2)]);
        assert_eq!(by_count(&ids, false), vec![(1, 2), (5, 2), (9, 2)]);
    }
}
