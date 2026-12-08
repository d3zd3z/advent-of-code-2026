use std::collections::BTreeMap;

fn frequencies(input: &str) -> Vec<(u64, usize)> {
    let mut counts = BTreeMap::new();
    for id in input.split_whitespace().map(|s| {
        s.parse::<u64>()
            .unwrap_or_else(|e| panic!("invalid ID {s:?}: {e}"))
    }) {
        *counts.entry(id).or_insert(0usize) += 1;
    }
    counts.into_iter().collect()
}

fn part1(input: &str) -> u64 {
    let mut ids = frequencies(input);
    ids.sort_unstable_by(|(id_a, count_a), (id_b, count_b)| {
        count_b.cmp(count_a).then_with(|| id_a.cmp(id_b))
    });
    assert!(ids.len() >= 3, "input contains fewer than three distinct IDs");

    ids.iter().take(3).map(|(id, _)| *id).product()
}

fn part2(input: &str) -> u64 {
    let mut ids = frequencies(input);
    ids.sort_unstable_by(|(id_a, count_a), (id_b, count_b)| {
        count_a.cmp(count_b).then_with(|| id_a.cmp(id_b))
    });
    assert!(ids.len() >= 3, "input contains fewer than three distinct IDs");

    ids.iter().take(3).map(|(id, _)| *id).product()
}

fn main() {
    let input = aoc::read_input("inputs/day-01a.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};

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
        assert_eq!(part1(EXAMPLE), 186_276);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 193_050);
    }
}
