fn minimum_instructions(barcode: &[u8]) -> usize {
    let len = barcode.len();
    assert!(len > 0, "barcode must not be empty");

    // A period cannot divide the distance between two different known colors.
    let mut conflicting_distances = vec![false; len];
    for (i, &color) in barcode.iter().enumerate() {
        if color == b'?' {
            continue;
        }
        for (j, &previous) in barcode[..i].iter().enumerate() {
            if previous != b'?' && previous != color {
                conflicting_distances[i - j] = true;
            }
        }
    }

    (1..=len)
        .find(|&period| {
            (period..len)
                .step_by(period)
                .all(|distance| !conflicting_distances[distance])
        })
        .expect("the full barcode length is always a valid period")
}

fn part1(input: &str) -> usize {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| minimum_instructions(line.as_bytes()))
        .sum()
}

fn part2(input: &str) -> usize {
    let barcode: Vec<u8> = input
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace())
        .collect();
    minimum_instructions(&barcode)
}

fn main() {
    let input = aoc::read_input("inputs/day-04a.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::{minimum_instructions, part1, part2};

    #[test]
    fn examples() {
        let input = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
        let lengths = [3, 2, 5, 4, 1, 1];

        for (line, &expected) in input.lines().zip(&lengths) {
            assert_eq!(minimum_instructions(line.as_bytes()), expected, "{line}");
        }
        assert_eq!(part1(input), 16);
    }

    #[test]
    fn part2_example() {
        let input = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";
        assert_eq!(part2(input), 16);
    }
}
