fn part1(input: &str) -> u64 {
    let mut cur = 0u64;
    let mut total = 0;
    for c in input.trim().chars() {
        let t = "roygbv".find(c).unwrap() as u64;
        let d = (t + 6 - cur) % 6;
        total += if d == 0 { 6 } else { d };
        cur = t;
    }
    total
}

fn part2(input: &str) -> u64 {
    let mut cnt = [0u32; 6];
    for c in input.trim().chars() {
        cnt["roygbv".find(c).unwrap()] += 1;
    }
    let n: u32 = cnt.iter().sum();
    let mut cur = 0usize;
    let mut total = 0;
    for _ in 0..n {
        // pick available color with the largest distance
        let (t, d) = (0..6)
            .filter(|&t| cnt[t] > 0)
            .map(|t| {
                let d = (t + 6 - cur) % 6;
                (t, if d == 0 { 6 } else { d })
            })
            .max_by_key(|&(_, d)| d)
            .unwrap();
        cnt[t] -= 1;
        total += d as u64;
        cur = t;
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
    fn examples() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
