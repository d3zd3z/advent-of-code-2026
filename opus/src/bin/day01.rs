use std::collections::HashMap;

/// Count occurrences of each ID, sorted by descending count (ties by ID).
fn counts_by_frequency(input: &str) -> Vec<(u64, usize)> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let id: u64 = line.parse().expect("bad ID");
        *counts.entry(id).or_default() += 1;
    }
    let mut by_count: Vec<(u64, usize)> = counts.into_iter().collect();
    by_count.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    assert!(by_count.len() >= 3, "fewer than three distinct IDs");
    by_count
}

/// Product of the first three IDs in `ordered`, warning on an ambiguous cut.
fn product_of_first_three<'a>(mut ordered: impl Iterator<Item = &'a (u64, usize)>, what: &str) -> u64 {
    let top: Vec<_> = ordered.by_ref().take(3).collect();
    if let Some(next) = ordered.next() {
        if next.1 == top[2].1 {
            eprintln!("warning: tie for third {what} ID");
        }
    }
    top.iter().map(|&&(id, _)| id).product()
}

/// Product of the three most frequently occurring IDs.
fn part1(input: &str) -> u64 {
    product_of_first_three(counts_by_frequency(input).iter(), "most common")
}

/// Product of the three least frequently occurring IDs.
fn part2(input: &str) -> u64 {
    product_of_first_three(counts_by_frequency(input).iter().rev(), "least common")
}

fn main() {
    let input = aoc::read_input("inputs/day-01a.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
