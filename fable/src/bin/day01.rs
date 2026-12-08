//! Day 1: Dusty Shed

use std::collections::HashMap;

/// IDs with their occurrence counts, most common first (ties broken by ID).
fn ranked(input: &str) -> Vec<(u64, usize)> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for tok in input.split_whitespace() {
        let id: u64 = tok.parse().unwrap_or_else(|e| panic!("bad ID {tok:?}: {e}"));
        *counts.entry(id).or_default() += 1;
    }
    let mut v: Vec<_> = counts.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

fn part1(input: &str) -> u64 {
    let v = ranked(input);
    assert!(v.len() >= 3, "need at least three distinct IDs");
    if v.len() > 3 && v[2].1 == v[3].1 {
        eprintln!("warning: tie for third place: {:?}", &v[..v.len().min(6)]);
    }
    v[..3].iter().map(|&(id, _)| id).product()
}

fn part2(input: &str) -> u64 {
    let v = ranked(input);
    let n = v.len();
    assert!(n >= 3, "need at least three distinct IDs");
    if n > 3 && v[n - 3].1 == v[n - 4].1 {
        eprintln!("warning: tie for third-least place: {:?}", &v[n.saturating_sub(6)..]);
    }
    v[n - 3..].iter().map(|&(id, _)| id).product()
}

fn main() {
    let input = aoc::read_input("inputs/day-01a.txt");
    eprintln!("top: {:?}", &ranked(&input)[..6]);
    let v = ranked(&input);
    eprintln!("bottom: {:?}", &v[v.len() - 6..]);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57 57 55 57 76 78 57 45 43 78 43 76 43 78 57 45 57 76 43 43 76";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
