use std::collections::HashMap;

fn ranked(input: &str) -> Vec<(u64, usize)> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for l in input.lines().filter(|l| !l.trim().is_empty()) {
        *counts.entry(l.trim().parse().unwrap()).or_default() += 1;
    }
    let mut v: Vec<_> = counts.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

fn part1(input: &str) -> u64 {
    ranked(input).iter().take(3).map(|(id, _)| id).product()
}

fn part2(input: &str) -> u64 {
    ranked(input).iter().rev().take(3).map(|(id, _)| id).product()
}

fn main() {
    let input = aoc::read_input("inputs/day-01a.txt");
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        let s = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";
        assert_eq!(part1(s), 186276);
        assert_eq!(part2(s), 193050);
    }
}
