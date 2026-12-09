//! Day 5: Rhythmic Factory — a fancy microwave whose buttons transform the
//! displayed number. Part 1 asks for the sum of every distinct number
//! reachable from `0` with at most three button presses. Part 2 allows any
//! number of presses, but the screen holds at most four digits: a press
//! whose result would exceed `9999` does nothing instead.

use std::collections::HashSet;

#[derive(Clone, Copy, Debug)]
enum Button {
    /// `[A]`: append digit `A` (replacing a displayed `0`).
    Digit(u64),
    /// `[*A]`: multiply by `A`.
    Mul(u64),
    /// `[/A]`: divide by `A`, rounded down.
    Div(u64),
    /// `[A->B]`: replace every digit `A` with digit `B` in the display.
    Replace(char, char),
    /// `[oct]`: reinterpret the octal representation's digits as a number.
    Oct,
    /// `[bksp]`: drop the rightmost digit (single digit becomes `0`).
    Bksp,
}

impl Button {
    fn parse(token: &str) -> Button {
        let inner = token
            .strip_prefix('[')
            .and_then(|t| t.strip_suffix(']'))
            .unwrap_or_else(|| panic!("bad button token: {token}"));
        match inner {
            "oct" => Button::Oct,
            "bksp" => Button::Bksp,
            _ => {
                if let Some(a) = inner.strip_prefix('*') {
                    Button::Mul(a.parse().expect("bad multiplier"))
                } else if let Some(a) = inner.strip_prefix('/') {
                    Button::Div(a.parse().expect("bad divisor"))
                } else if let Some((a, b)) = inner.split_once("->") {
                    let digit = |s: &str| -> char {
                        let d: u8 = s.parse().expect("bad replacement digit");
                        assert!(d < 10);
                        (b'0' + d) as char
                    };
                    Button::Replace(digit(a), digit(b))
                } else {
                    let d: u64 = inner.parse().expect("bad digit button");
                    assert!(d < 10);
                    Button::Digit(d)
                }
            }
        }
    }

    fn apply(&self, v: u64) -> u64 {
        match *self {
            Button::Digit(d) => {
                if v == 0 {
                    d
                } else {
                    v * 10 + d
                }
            }
            Button::Mul(a) => v * a,
            Button::Div(a) => v / a,
            Button::Replace(a, b) => v
                .to_string()
                .chars()
                .map(|c| if c == a { b } else { c })
                .collect::<String>()
                .parse()
                .expect("replacement produced no digits"),
            Button::Oct => format!("{v:o}").parse().unwrap(),
            Button::Bksp => v / 10,
        }
    }
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input.split_whitespace().map(Button::parse).collect()
}

/// Every distinct value reachable from `0` in at most `max_presses` presses.
///
/// Breadth-first search over display values: a value first seen at depth `d`
/// needs no re-expansion at greater depth, since all its successors are then
/// already reachable in `<= d + 1` presses.
fn reachable(buttons: &[Button], max_presses: usize) -> HashSet<u64> {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0u64];
    for _ in 0..max_presses {
        let mut next = Vec::new();
        for &v in &frontier {
            for b in buttons {
                let w = b.apply(v);
                if seen.insert(w) {
                    next.push(w);
                }
            }
        }
        frontier = next;
    }
    seen
}

fn part1(input: &str) -> u64 {
    reachable(&parse_buttons(input), 3).iter().sum()
}

/// Every distinct value reachable from `0` with any number of presses, given
/// the four-digit screen limit: a press whose result would exceed `9999`
/// leaves the display unchanged. The state space is therefore `0..=9999`,
/// so an exhaustive graph search terminates.
fn reachable_capped(buttons: &[Button]) -> HashSet<u64> {
    let mut seen = HashSet::from([0]);
    let mut stack = vec![0u64];
    while let Some(v) = stack.pop() {
        for b in buttons {
            let w = b.apply(v);
            let w = if w > 9999 { v } else { w };
            if seen.insert(w) {
                stack.push(w);
            }
        }
    }
    seen
}

fn part2(input: &str) -> u64 {
    reachable_capped(&parse_buttons(input)).iter().sum()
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
    fn button_semantics() {
        use Button::*;
        // Examples given in the puzzle text.
        assert_eq!(Digit(3).apply(0), 3);
        assert_eq!(Digit(3).apply(3), 33);
        assert_eq!(Mul(11).apply(0), 0);
        assert_eq!(Mul(11).apply(123), 1353);
        assert_eq!(Div(7).apply(118), 16);
        assert_eq!(Div(7).apply(16), 2);
        assert_eq!(Replace('1', '8').apply(101), 808);
        assert_eq!(Replace('0', '8').apply(0), 8);
        assert_eq!(Oct.apply(123), 173);
        assert_eq!(Oct.apply(173), 255);
        assert_eq!(Bksp.apply(26), 2);
        assert_eq!(Bksp.apply(2), 0);
        assert_eq!(Bksp.apply(0), 0);
        // Replacement may erase leading digits: 100 with [1->0] is "000" = 0.
        assert_eq!(Replace('1', '0').apply(100), 0);
        assert_eq!(Oct.apply(0), 0);
    }

    #[test]
    fn example_reachable_set() {
        let expected: HashSet<u64> = [
            0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143,
            729, 819, 891, 999,
        ]
        .into_iter()
        .collect();
        assert_eq!(reachable(&parse_buttons(EXAMPLE), 3), expected);
    }

    #[test]
    fn example_sum() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    /// Cross-check the BFS against brute-force enumeration of every press
    /// sequence of length 0..=3.
    #[test]
    fn cross_check_brute_force() {
        for input in [EXAMPLE, include_str!("../../inputs/day-05a.txt")] {
            let buttons = parse_buttons(input);
            let mut brute = HashSet::from([0]);
            let mut seqs = vec![0u64];
            for _ in 0..3 {
                let mut next = Vec::new();
                for &v in &seqs {
                    for b in &buttons {
                        let w = b.apply(v);
                        brute.insert(w);
                        next.push(w);
                    }
                }
                seqs = next;
            }
            assert_eq!(reachable(&buttons, 3), brute);
        }
    }

    #[test]
    fn example_part2_sum() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }

    #[test]
    fn four_digit_cap() {
        // [*2] doubles until 8192; the next doubling (16384) does nothing.
        // Appending [4] works below 1000 but not at 1024 or above.
        let buttons = parse_buttons("[4] [*2]");
        let set = reachable_capped(&buttons);
        assert!(set.contains(&8192));
        assert!(!set.contains(&16384));
        assert!(set.contains(&5124)); // [4][*2]... = 512, then [4]
        assert!(!set.contains(&10244)); // 1024 with [4] would overflow
        assert!(set.iter().all(|&v| v <= 9999));
    }

    /// Every part-1 value fits on the four-digit screen, so the capped
    /// unlimited-press search must contain the whole part-1 set.
    #[test]
    fn part1_subset_of_part2() {
        for input in [EXAMPLE, include_str!("../../inputs/day-05a.txt")] {
            let buttons = parse_buttons(input);
            let short = reachable(&buttons, 3);
            let long = reachable_capped(&buttons);
            assert!(short.is_subset(&long));
        }
    }
}
