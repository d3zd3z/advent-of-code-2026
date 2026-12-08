const COLORS: [u8; 6] = *b"roygbv";

fn color_index(instruction: u8) -> usize {
    COLORS
        .iter()
        .position(|&color| color == instruction)
        .expect("instruction must be a waypoint color")
}

fn distance(position: usize, target: usize) -> usize {
    let distance = (target + COLORS.len() - position) % COLORS.len();
    if distance == 0 { COLORS.len() } else { distance }
}

fn part1(input: &str) -> u64 {
    let mut position = 0usize; // The robot starts at a red waypoint.

    input
        .bytes()
        .filter(|byte| COLORS.contains(byte))
        .map(|instruction| {
            let target = color_index(instruction);
            let traveled = distance(position, target);
            position = target;
            traveled as u64
        })
        .sum()
}

fn part2(input: &str) -> u64 {
    let mut counts = [0usize; COLORS.len()];
    let mut remaining = 0;
    for instruction in input.bytes().filter(|byte| COLORS.contains(byte)) {
        counts[color_index(instruction)] += 1;
        remaining += 1;
    }

    let mut position = 0usize;
    let mut total = 0u64;
    while remaining > 0 {
        let (target, traveled) = (1..=COLORS.len())
            .rev()
            .map(|distance| ((position + distance) % COLORS.len(), distance))
            .find(|&(target, _)| counts[target] > 0)
            .expect("an instruction must remain");

        counts[target] -= 1;
        remaining -= 1;
        position = target;
        total += traveled as u64;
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
    use super::{part1, part2};

    #[test]
    fn part1_examples() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
