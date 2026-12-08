//! Day 5: Rhythmic Factory.
//!
//! Part 1: the fancy microwave has a set of buttons. Starting from the display
//! `0`, find every number reachable with at most three presses and sum the
//! distinct values.

use aoc::read_input;
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Button {
    /// `[A]`: append the digits of `A` (a `0` display is replaced).
    Append(String),
    /// `[*A]`: multiply by `A`.
    Mul(u64),
    /// `[/A]`: integer division by `A`.
    Div(u64),
    /// `[A->B]`: replace every occurrence of the digits `A` with `B`.
    Replace(String, String),
    /// `[oct]`: display the octal representation, read back as decimal digits.
    Oct,
    /// `[bksp]`: drop the rightmost digit (`0` if only one digit).
    Bksp,
}

fn parse_buttons(input: &str) -> Vec<Button> {
    let mut buttons = Vec::new();
    let mut rest = input;
    while let Some(start) = rest.find('[') {
        let end = rest[start..]
            .find(']')
            .map(|e| start + e)
            .unwrap_or_else(|| panic!("unterminated button in {rest:?}"));
        let body = rest[start + 1..end].trim();
        buttons.push(parse_button(body));
        rest = &rest[end + 1..];
    }
    buttons
}

fn parse_button(body: &str) -> Button {
    if body == "oct" {
        Button::Oct
    } else if body == "bksp" {
        Button::Bksp
    } else if let Some(a) = body.strip_prefix('*') {
        Button::Mul(a.parse().unwrap_or_else(|_| panic!("bad multiplier {body:?}")))
    } else if let Some(a) = body.strip_prefix('/') {
        Button::Div(a.parse().unwrap_or_else(|_| panic!("bad divisor {body:?}")))
    } else if let Some((a, b)) = body.split_once("->") {
        Button::Replace(a.to_string(), b.to_string())
    } else if !body.is_empty() && body.bytes().all(|c| c.is_ascii_digit()) {
        Button::Append(body.to_string())
    } else {
        panic!("unknown button {body:?}")
    }
}

/// Apply one press to the display value. `None` if the result does not fit in
/// a `u64` (such presses are unreachable for our purposes).
fn press(value: u64, button: &Button) -> Option<u64> {
    match button {
        Button::Append(digits) => {
            if value == 0 {
                digits.parse().ok()
            } else {
                format!("{value}{digits}").parse().ok()
            }
        }
        Button::Mul(a) => value.checked_mul(*a),
        Button::Div(a) => value.checked_div(*a),
        Button::Replace(a, b) => format!("{value}").replace(a.as_str(), b).parse().ok(),
        Button::Oct => format!("{value:o}").parse().ok(),
        Button::Bksp => Some(value / 10),
    }
}

/// Every value reachable with at most `max_presses` presses from `0`.
fn reachable(buttons: &[Button], max_presses: usize) -> BTreeSet<u64> {
    let mut all = BTreeSet::from([0u64]);
    let mut frontier = BTreeSet::from([0u64]);
    for _ in 0..max_presses {
        let mut next = BTreeSet::new();
        for &v in &frontier {
            for b in buttons {
                if let Some(w) = press(v, b) {
                    next.insert(w);
                }
            }
        }
        all.extend(next.iter().copied());
        frontier = next;
    }
    all
}

fn part1(input: &str) -> u64 {
    let buttons = parse_buttons(input);
    reachable(&buttons, 3).iter().sum()
}

/// Part 2: the display holds at most four digits. A press whose result would
/// exceed that does nothing, so the reachable values are exactly the states of
/// a BFS over `0..=9999` with unlimited presses.
fn part2(input: &str) -> u64 {
    sum_bounded(&parse_buttons(input))
}

fn sum_bounded(buttons: &[Button]) -> u64 {
    const MAX: u64 = 9999;
    let mut seen = vec![false; MAX as usize + 1];
    seen[0] = true;
    let mut stack = vec![0u64];
    while let Some(v) = stack.pop() {
        for b in buttons {
            if let Some(w) = press(v, b).filter(|&w| w <= MAX) {
                if !seen[w as usize] {
                    seen[w as usize] = true;
                    stack.push(w);
                }
            }
        }
    }
    seen.iter()
        .enumerate()
        .filter(|&(_, &s)| s)
        .map(|(v, _)| v as u64)
        .sum()
}

fn main() {
    let input = read_input("inputs/day-05a.txt");
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let buttons = parse_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]");
        let reach = reachable(&buttons, 3);
        let expected = [
            0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891,
            999,
        ];
        assert_eq!(reach.iter().copied().collect::<Vec<_>>(), expected.to_vec());
        assert_eq!(reach.iter().sum::<u64>(), 4268);
    }

    #[test]
    fn example_part2() {
        let buttons = parse_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(sum_bounded(&buttons), 35332647);
    }

    #[test]
    fn single_press_semantics() {
        assert_eq!(press(0, &Button::Append("0".into())), Some(0));
        assert_eq!(press(123, &Button::Oct), Some(173));
        assert_eq!(press(173, &Button::Oct), Some(255));
        assert_eq!(press(118, &Button::Div(7)), Some(16));
        assert_eq!(press(101, &Button::Replace("1".into(), "8".into())), Some(808));
        assert_eq!(press(0, &Button::Replace("0".into(), "8".into())), Some(8));
        assert_eq!(press(26, &Button::Bksp), Some(2));
        assert_eq!(press(2, &Button::Bksp), Some(0));
        assert_eq!(press(0, &Button::Mul(11)), Some(0));
        assert_eq!(press(123, &Button::Mul(11)), Some(1353));
    }
}
