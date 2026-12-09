//! Day 5: Rhythmic Factory.
//! Part 1: starting from a display of `0`, find every number reachable with
//!         at most three button presses on the fancy microwave's buttons;
//!         sum each distinct number once.
//! Part 2: the screen shows at most four digits (a button whose result would
//!         need more digits does nothing); sum every number reachable with
//!         any number of button presses.

use std::collections::HashSet;

use aoc::read_input;

/// One fancy-microwave button.
#[derive(Clone, Debug)]
enum Button {
    /// `[A]`: append digit A (replaces `0`).
    Append(u64),
    /// `[*A]`: multiply by A.
    Mul(u64),
    /// `[/A]`: divide by A, rounded down.
    Div(u64),
    /// `[A->B]`: replace every digit A with digit B.
    Replace(char, char),
    /// `[oct]`: show the decimal digits of the octal representation.
    Oct,
    /// `[bksp]`: remove the rightmost digit.
    Bksp,
}

fn parse_button(token: &str) -> Button {
    let inner = token
        .trim()
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or_else(|| panic!("malformed button: {token:?}"));
    match inner {
        "oct" => Button::Oct,
        "bksp" => Button::Bksp,
        _ if inner.starts_with('*') => {
            Button::Mul(inner[1..].parse().expect("multiplier"))
        }
        _ if inner.starts_with('/') => {
            Button::Div(inner[1..].parse().expect("divisor"))
        }
        _ => {
            if let Some((a, b)) = inner.split_once("->") {
                Button::Replace(
                    a.chars().next().expect("digit"),
                    b.chars().next().expect("digit"),
                )
            } else {
                Button::Append(inner.parse().expect("digit"))
            }
        }
    }
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(parse_button)
        .collect()
}

/// Apply one button to the displayed value.
fn apply(button: &Button, value: u64) -> u64 {
    match button {
        Button::Append(a) => {
            // Appending to 0 replaces it, which is the same as 0*10 + a.
            value * 10 + a
        }
        Button::Mul(a) => value * a,
        Button::Div(a) => value / a,
        Button::Replace(from, to) => value
            .to_string()
            .chars()
            .map(|c| if c == *from { *to } else { c })
            .collect::<String>()
            .parse()
            .expect("digits"),
        Button::Oct => format!("{:o}", value).parse().expect("digits"),
        Button::Bksp => value / 10,
    }
}

/// Sum of every distinct number reachable from 0 with at most `max_presses`
/// button presses.
fn reachable_sum(buttons: &[Button], max_presses: usize) -> u64 {
    let mut seen: HashSet<u64> = HashSet::new();
    seen.insert(0);
    let mut frontier = vec![0u64];
    for _ in 0..max_presses {
        let mut next = Vec::new();
        for &value in &frontier {
            for button in buttons {
                let nv = apply(button, value);
                if seen.insert(nv) {
                    next.push(nv);
                }
            }
        }
        frontier = next;
    }
    seen.iter().sum()
}

/// The screen shows at most four digits.
const MAX_DISPLAY: u64 = 9999;

/// Apply one button under the four-digit limit: if the result would exceed
/// four digits, the button does nothing (the value is unchanged).
fn apply_capped(button: &Button, value: u64) -> u64 {
    let result: u128 = match button {
        Button::Append(a) => (value as u128) * 10 + *a as u128,
        Button::Mul(a) => (value as u128) * (*a as u128),
        Button::Div(a) => (value / a) as u128,
        Button::Replace(from, to) => value
            .to_string()
            .chars()
            .map(|c| if c == *from { *to } else { c })
            .collect::<String>()
            .parse()
            .expect("digits"),
        Button::Oct => format!("{:o}", value).parse().expect("digits"),
        Button::Bksp => (value / 10) as u128,
    };
    if result > MAX_DISPLAY as u128 {
        value
    } else {
        result as u64
    }
}

/// Sum of every distinct number reachable from 0 with any number of button
/// presses, under the four-digit display limit. The limit bounds all states
/// to `0..=MAX_DISPLAY`, so a simple search over states suffices.
fn part2(input: &str) -> u64 {
    let buttons = parse_buttons(input);
    let mut seen = vec![false; (MAX_DISPLAY + 1) as usize];
    let mut stack = vec![0u64];
    seen[0] = true;
    let mut sum = 0u64;
    while let Some(value) = stack.pop() {
        sum += value;
        for button in &buttons {
            let nv = apply_capped(button, value);
            if !seen[nv as usize] {
                seen[nv as usize] = true;
                stack.push(nv);
            }
        }
    }
    sum
}

fn part1(input: &str) -> u64 {
    reachable_sum(&parse_buttons(input), 3)
}

#[test]
fn part1_example() {
    let example = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    assert_eq!(part1(example), 4268);
}

#[test]
fn part2_example() {
    let example = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    assert_eq!(part2(example), 35332647);
}

fn main() {
    let input = read_input("inputs/day-05a.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}