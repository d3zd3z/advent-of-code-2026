//! Day 5: Rhythmic Factory
//!
//! A "fancy microwave" has unusual buttons: append a number, multiply,
//! integer-divide, replace digit substrings, convert to octal digits, and
//! backspace. Starting from `0`, find every number reachable with at most
//! three button presses; the answer is the sum of those distinct numbers.
//!
//! With at most ~9 buttons and 3 presses there are under a thousand press
//! sequences, so we simply enumerate them all (DFS) and collect the distinct
//! displayed values in a set.

use std::collections::HashSet;

/// The screen shows at most four digits; a button whose result would exceed
/// this does nothing instead.
const MAX_DISPLAY: u64 = 9999;

/// One microwave button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    /// `[A]` — append A's digits (a displayed `0` is replaced by A).
    Append(u64),
    /// `[*A]` — multiply by A.
    Mul(u64),
    /// `[/A]` — divide by A, rounded down.
    Div(u64),
    /// `[A->B]` — replace every occurrence of A's digits with B's.
    Replace(u64, u64),
    /// `[oct]` — show the value's octal digits.
    Oct,
    /// `[bksp]` — remove the rightmost digit.
    Bksp,
}

impl Button {
    /// Apply the button to the displayed value.
    fn apply(&self, v: u64) -> u64 {
        match *self {
            Button::Append(a) => {
                if v == 0 {
                    a
                } else {
                    format!("{v}{a}").parse().unwrap()
                }
            }
            Button::Mul(a) => v * a,
            Button::Div(a) => v / a,
            Button::Replace(a, b) => v
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Button::Oct => format!("{v:o}").parse().unwrap(),
            Button::Bksp => v / 10,
        }
    }
}

/// Parse the button list, e.g. `[1->9] [*7] [oct] [0->9] [3] [bksp]`.
fn parse_buttons(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|tok| {
            let inner = tok
                .strip_prefix('[')
                .and_then(|t| t.strip_suffix(']'))
                .unwrap_or_else(|| panic!("bad button token: {tok}"));
            if inner == "oct" {
                Button::Oct
            } else if inner == "bksp" {
                Button::Bksp
            } else if let Some(a) = inner.strip_prefix('*') {
                Button::Mul(a.parse().unwrap())
            } else if let Some(a) = inner.strip_prefix('/') {
                Button::Div(a.parse().unwrap())
            } else if let Some((a, b)) = inner.split_once("->") {
                Button::Replace(a.parse().unwrap(), b.parse().unwrap())
            } else {
                Button::Append(inner.parse().unwrap())
            }
        })
        .collect()
}

/// Every distinct value reachable from `0` with at most `presses` presses.
fn reachable(buttons: &[Button], presses: usize) -> HashSet<u64> {
    let mut seen = HashSet::new();
    fn go(buttons: &[Button], left: usize, v: u64, seen: &mut HashSet<u64>) {
        seen.insert(v);
        if left == 0 {
            return;
        }
        for b in buttons {
            go(buttons, left - 1, b.apply(v), seen);
        }
    }
    go(buttons, presses, 0, &mut seen);
    seen
}

/// Every distinct value reachable with *any* number of presses. The screen
/// limit makes the state space finite (0..=9999), so this is a plain graph
/// closure from `0`; overflowing buttons are self-loops.
fn reachable_unlimited(buttons: &[Button]) -> HashSet<u64> {
    let mut seen: HashSet<u64> = HashSet::new();
    let mut stack = vec![0];
    while let Some(v) = stack.pop() {
        if !seen.insert(v) {
            continue;
        }
        for b in buttons {
            let w = b.apply(v);
            let w = if w > MAX_DISPLAY { v } else { w };
            if !seen.contains(&w) {
                stack.push(w);
            }
        }
    }
    seen
}

/// Sum of every number reachable in at most three button presses.
fn part1(input: &str) -> u64 {
    let buttons = parse_buttons(input);
    reachable(&buttons, 3).into_iter().sum()
}

/// Sum of every number reachable in any number of button presses.
fn part2(input: &str) -> u64 {
    let buttons = parse_buttons(input);
    reachable_unlimited(&buttons).into_iter().sum()
}

fn main() {
    let input = aoc::read_input("inputs/day-05a.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn button_behaviour() {
        // [A] appends, replacing a displayed 0.
        assert_eq!(Button::Append(3).apply(0), 3);
        assert_eq!(Button::Append(3).apply(3), 33);
        // [*A] multiplies.
        assert_eq!(Button::Mul(11).apply(0), 0);
        assert_eq!(Button::Mul(11).apply(123), 1353);
        // [/A] divides, rounding down.
        assert_eq!(Button::Div(7).apply(118), 16);
        assert_eq!(Button::Div(7).apply(16), 2);
        // [A->B] replaces all instances of A with B.
        assert_eq!(Button::Replace(1, 8).apply(101), 808);
        assert_eq!(Button::Replace(0, 8).apply(0), 8);
        // [oct] shows the octal digits.
        assert_eq!(Button::Oct.apply(123), 173);
        assert_eq!(Button::Oct.apply(173), 255);
        // [bksp] removes the rightmost digit.
        assert_eq!(Button::Bksp.apply(26), 2);
        assert_eq!(Button::Bksp.apply(2), 0);
        assert_eq!(Button::Bksp.apply(0), 0);
    }

    #[test]
    fn example_reachable_values() {
        let buttons = parse_buttons(EXAMPLE);
        let got = reachable(&buttons, 3);
        let want: HashSet<u64> = [
            0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891,
            999,
        ]
        .into_iter()
        .collect();
        assert_eq!(got, want);
    }

    #[test]
    fn example_sum() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn example_sum_unlimited() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
