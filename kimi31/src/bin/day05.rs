use std::collections::HashSet;

#[derive(Debug, PartialEq, Eq)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(String, String),
    Octal,
    Backspace,
}

impl Button {
    fn parse(token: &str) -> Self {
        let label = token
            .trim()
            .strip_prefix('[')
            .and_then(|token| token.strip_suffix(']'))
            .expect("button must be enclosed in brackets");

        match label {
            "oct" => Self::Octal,
            "bksp" => Self::Backspace,
            _ => {
                if let Some((from, to)) = label.split_once("->") {
                    Self::Replace(from.to_owned(), to.to_owned())
                } else if let Some(factor) = label.strip_prefix('*') {
                    Self::Multiply(factor.parse().expect("invalid multiplication factor"))
                } else if let Some(divisor) = label.strip_prefix('/') {
                    Self::Divide(divisor.parse().expect("invalid divisor"))
                } else {
                    Self::Append(label.parse().expect("invalid digits to append"))
                }
            }
        }
    }

    fn press(&self, value: u64) -> u64 {
        match self {
            Self::Append(digits) => {
                if value == 0 {
                    *digits
                } else {
                    format!("{value}{digits}")
                        .parse()
                        .expect("appended value does not fit in u64")
                }
            }
            Self::Multiply(factor) => value
                .checked_mul(*factor)
                .expect("multiplication overflowed u64"),
            Self::Divide(divisor) => value / divisor,
            Self::Replace(from, to) => value
                .to_string()
                .replace(from, to)
                .parse()
                .expect("replacement produced an invalid value"),
            Self::Octal => format!("{value:o}")
                .parse()
                .expect("octal representation does not fit in u64"),
            Self::Backspace => value / 10,
        }
    }
}

fn reachable(input: &str, presses: usize) -> HashSet<u64> {
    let buttons: Vec<Button> = input.split_whitespace().map(Button::parse).collect();
    let mut reached = HashSet::from([0]);
    let mut frontier = HashSet::from([0]);

    for _ in 0..presses {
        let mut next_frontier = HashSet::new();
        for &value in &frontier {
            for button in &buttons {
                let next = button.press(value);
                if reached.insert(next) {
                    next_frontier.insert(next);
                }
            }
        }
        frontier = next_frontier;
    }

    reached
}

fn part1(input: &str) -> u64 {
    reachable(input, 3).into_iter().sum()
}

fn part2(input: &str) -> u64 {
    let buttons: Vec<Button> = input.split_whitespace().map(Button::parse).collect();
    let mut seen = [false; 10_000];
    let mut stack = vec![0];
    let mut sum = 0;
    seen[0] = true;

    while let Some(value) = stack.pop() {
        sum += value;
        for button in &buttons {
            let result = button.press(value);
            let next = if result <= 9999 { result } else { value };
            if !seen[next as usize] {
                seen[next as usize] = true;
                stack.push(next);
            }
        }
    }

    sum
}

fn main() {
    let input = aoc::read_input("inputs/day-05a.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::{Button, part1, part2, reachable};
    use std::collections::HashSet;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn button_examples() {
        assert_eq!(Button::parse("[3]").press(0), 3);
        assert_eq!(Button::parse("[3]").press(3), 33);
        assert_eq!(Button::parse("[*11]").press(123), 1353);
        assert_eq!(Button::parse("[/7]").press(118), 16);
        assert_eq!(Button::parse("[1->8]").press(101), 808);
        assert_eq!(Button::parse("[0->8]").press(0), 8);
        assert_eq!(Button::parse("[oct]").press(123), 173);
        assert_eq!(Button::parse("[bksp]").press(26), 2);
        assert_eq!(Button::parse("[bksp]").press(0), 0);
    }

    #[test]
    fn example_reachable_values() {
        let expected: HashSet<u64> = [
            0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729,
            819, 891, 999,
        ]
        .into_iter()
        .collect();
        assert_eq!(reachable(EXAMPLE, 3), expected);
    }

    #[test]
    fn example_sum() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 35_332_647);
    }
}
