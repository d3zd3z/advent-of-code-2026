//! Day 5: Rhythmic Factory.

use std::collections::HashSet;

type Val = u128;

#[derive(Debug, Clone)]
enum Button {
    Append(String),
    Mul(Val),
    Div(Val),
    Replace(String, String),
    Oct,
    Bksp,
}

fn parse(input: &str) -> Vec<Button> {
    let mut buttons = Vec::new();
    let mut rest = input;
    while let Some(start) = rest.find('[') {
        let end = start + rest[start..].find(']').expect("unclosed button");
        let label = &rest[start + 1..end];
        rest = &rest[end + 1..];
        let b = if label == "oct" {
            Button::Oct
        } else if label == "bksp" {
            Button::Bksp
        } else if let Some(n) = label.strip_prefix('*') {
            Button::Mul(n.parse().unwrap())
        } else if let Some(n) = label.strip_prefix('/') {
            Button::Div(n.parse().unwrap())
        } else if let Some((a, b)) = label.split_once("->") {
            Button::Replace(a.to_string(), b.to_string())
        } else {
            assert!(label.bytes().all(|c| c.is_ascii_digit()), "bad button {label}");
            Button::Append(label.to_string())
        };
        buttons.push(b);
    }
    buttons
}

fn from_digits(s: &str) -> Val {
    if s.is_empty() {
        0
    } else {
        s.parse().unwrap_or_else(|_| panic!("value overflow: {s}"))
    }
}

fn press(v: Val, b: &Button) -> Option<Val> {
    Some(match b {
        Button::Append(a) => {
            if v == 0 {
                from_digits(a)
            } else {
                from_digits(&format!("{v}{a}"))
            }
        }
        Button::Mul(a) => v.checked_mul(*a).expect("mul overflow"),
        Button::Div(a) => {
            if *a == 0 {
                return None;
            }
            v / a
        }
        Button::Replace(a, b) => from_digits(&v.to_string().replace(a.as_str(), b)),
        Button::Oct => from_digits(&format!("{v:o}")),
        Button::Bksp => v / 10,
    })
}

/// All values reachable from 0 in at most `presses` button presses (or any
/// number of presses if `None`). Presses that would produce a value above
/// `limit` do nothing.
fn reachable(buttons: &[Button], presses: Option<usize>, limit: Option<Val>) -> HashSet<Val> {
    let mut seen: HashSet<Val> = HashSet::from([0]);
    let mut frontier = vec![0];
    let mut step = 0;
    while !frontier.is_empty() && presses.is_none_or(|p| step < p) {
        step += 1;
        let mut next = Vec::new();
        for &v in &frontier {
            for b in buttons {
                if let Some(n) = press(v, b) {
                    if limit.is_some_and(|l| n > l) {
                        continue;
                    }
                    if seen.insert(n) {
                        next.push(n);
                    }
                }
            }
        }
        frontier = next;
    }
    seen
}

fn part1(input: &str) -> Val {
    reachable(&parse(input), Some(3), None).iter().sum()
}

fn part2(input: &str) -> Val {
    reachable(&parse(input), None, Some(9999)).iter().sum()
}

fn main() {
    let input = aoc::read_input("inputs/day-05a.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]\n";

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }

    #[test]
    fn button_examples() {
        assert_eq!(press(123, &Button::Mul(11)), Some(1353));
        assert_eq!(press(118, &Button::Div(7)), Some(16));
        assert_eq!(press(101, &Button::Replace("1".into(), "8".into())), Some(808));
        assert_eq!(press(0, &Button::Replace("0".into(), "8".into())), Some(8));
        assert_eq!(press(123, &Button::Oct), Some(173));
        assert_eq!(press(173, &Button::Oct), Some(255));
        assert_eq!(press(26, &Button::Bksp), Some(2));
        assert_eq!(press(2, &Button::Bksp), Some(0));
        assert_eq!(press(3, &Button::Append("3".into())), Some(33));
    }
}
