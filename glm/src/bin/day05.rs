//! Day 5: Rhythmic Factory
//!
//! The input is the button list of a fancy microwave whose screen starts at
//! `0`. Buttons append a number, multiply, divide, replace one number with
//! another in the decimal display, show the digits of the octal
//! representation, or delete the last digit. Part 1 asks for the sum of every
//! number reachable with at most three button presses. Part 2 asks for the
//! sum of every number reachable with any number of presses on a screen that
//! shows at most four digits, where a button that would need a fifth digit
//! does nothing.

use aoc::read_input;
use std::collections::{BTreeSet, VecDeque};

/// The largest number the screen can display: four digits.
const SCREEN_MAX: u64 = 9_999;

/// A button of the fancy microwave, as labelled in the puzzle input.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Button {
    /// `[A]`: append `A` to the displayed value.
    Append(u64),
    /// `[*A]`: multiply the displayed value by `A`.
    Multiply(u64),
    /// `[/A]`: divide the displayed value by `A`, rounded down.
    Divide(u64),
    /// `[A->B]`: replace every `A` in the displayed value with `B`.
    Replace(u64, u64),
    /// `[oct]`: show the digits of the octal representation of the value.
    Octal,
    /// `[bksp]`: remove the rightmost digit.
    Backspace,
}

/// A number as typed on a button label; anything else is an error.
fn number(text: &str) -> u64 {
    text.parse()
        .unwrap_or_else(|e| panic!("invalid number {text:?} in a button: {e}"))
}

/// The value shown by a screen that displays the digits `digits`, or `None`
/// if that value does not fit in a `u64`.
fn from_digits(digits: &str) -> Option<u64> {
    digits.parse().ok()
}

/// Parse the buttons, each given as a `[label]` with or without whitespace
/// between the labels.
fn parse_buttons(input: &str) -> Vec<Button> {
    input
        .split('[')
        .filter(|rest| !rest.trim().is_empty())
        .map(|rest| {
            let label = rest
                .split_once(']')
                .unwrap_or_else(|| panic!("unterminated button label [{rest}"))
                .0;
            button(label)
        })
        .collect()
}

/// The button whose label (the text between the brackets) is `label`.
fn button(label: &str) -> Button {
    if label == "oct" {
        Button::Octal
    } else if label == "bksp" {
        Button::Backspace
    } else if let Some(a) = label.strip_prefix('*') {
        Button::Multiply(number(a))
    } else if let Some(a) = label.strip_prefix('/') {
        let a = number(a);
        assert!(a != 0, "[/0] would divide by zero");
        Button::Divide(a)
    } else if let Some((a, b)) = label.split_once("->") {
        Button::Replace(number(a), number(b))
    } else {
        Button::Append(number(label))
    }
}

impl Button {
    /// The number this button would display while `value` is shown, or
    /// `None` if that number does not fit in a `u64`.
    ///
    /// The screen shows a number in its usual decimal form, so a display such
    /// as `00` is the value `0`, and every button acts on that form.
    fn displayed(&self, value: u64) -> Option<u64> {
        match self {
            // Appending to `0` replaces it: `[3]` on `0` shows `3`, not `03`.
            Button::Append(a) if value == 0 => Some(*a),
            Button::Append(a) => from_digits(&format!("{value}{a}")),
            Button::Multiply(a) => value.checked_mul(*a),
            Button::Divide(a) => Some(value / a),
            Button::Replace(a, b) => from_digits(
                &value
                    .to_string()
                    .replace(&a.to_string(), &b.to_string()),
            ),
            // The octal digits are read as a decimal number: `[oct]` on `9`
            // shows `11`, and `[oct]` again shows `13`.
            Button::Octal => from_digits(&format!("{value:o}")),
            // Removing the last digit of a one-digit number leaves `0`.
            Button::Backspace => Some(value / 10),
        }
    }
}

/// The number shown after pressing `button` while `value` is shown on a
/// screen of unlimited digits.
fn press_unlimited(button: &Button, value: u64) -> u64 {
    button
        .displayed(value)
        .expect("button result does not fit in a u64")
}

/// The number shown after pressing `button` while `value` is shown on the
/// four-digit screen: a button that would display more than four digits does
/// nothing.
fn press(button: &Button, value: u64) -> u64 {
    match button.displayed(value) {
        Some(shown) if shown <= SCREEN_MAX => shown,
        _ => value,
    }
}

/// Every number reachable from `0` in at most `presses` button presses on a
/// screen of unlimited digits (part 1 states no limit).
///
/// The numbers reachable with exactly one more press are found from those
/// reachable with exactly `presses` presses; the union of all levels is the
/// answer.
fn reachable(buttons: &[Button], presses: usize) -> BTreeSet<u64> {
    let mut reachable = BTreeSet::from([0]);
    let mut level = vec![0];
    for _ in 0..presses {
        let mut next = BTreeSet::new();
        for value in level {
            for button in buttons {
                next.insert(press_unlimited(button, value));
            }
        }
        level = next.iter().copied().collect();
        reachable.extend(&next);
    }
    reachable
}

/// Every number reachable from `0` with any number of presses on the
/// four-digit screen.
///
/// Only `SCREEN_MAX + 1` different values can be shown, so every value is
/// pressed once, in the order it is first reached, and the search ends once
/// no new value appears.
fn reachable_ever(buttons: &[Button]) -> BTreeSet<u64> {
    let mut reachable = BTreeSet::from([0]);
    let mut queue = VecDeque::from([0]);
    while let Some(value) = queue.pop_front() {
        for button in buttons {
            let shown = press(button, value);
            if reachable.insert(shown) {
                queue.push_back(shown);
            }
        }
    }
    reachable
}

/// Part 1: the sum of every number reachable in at most three presses.
fn part1(buttons: &[Button]) -> u64 {
    reachable(buttons, 3).into_iter().sum()
}

/// Part 2: the sum of every number reachable in any number of presses on the
/// four-digit screen.
fn part2(buttons: &[Button]) -> u64 {
    reachable_ever(buttons).into_iter().sum()
}

fn main() {
    let input = read_input("inputs/day-05a.txt");
    let buttons = parse_buttons(&input);
    eprintln!("{} buttons: {buttons:?}", buttons.len());

    let reachable = reachable(&buttons, 3);
    eprintln!(
        "{} numbers reachable with at most three presses: {reachable:?}",
        reachable.len()
    );
    println!("Part 1: {}", part1(&buttons));

    let all = reachable_ever(&buttons);
    eprintln!(
        "{} of the {} four-digit numbers are reachable with any number of presses; the largest is {}",
        all.len(),
        SCREEN_MAX + 1,
        all.iter().next_back().unwrap_or(&0)
    );
    println!("Part 2: {}", part2(&buttons));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The example button list from the puzzle text.
    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]\n";

    /// Every number reachable in the example except `0`, with the method given
    /// for it in the puzzle text.
    const EXAMPLE_METHODS: [(&str, u64); 21] = [
        ("[9][oct][bksp]", 1),
        ("[9][/2][/2]", 2),
        ("[9][/2]", 4),
        ("[9][oct][/2]", 5),
        ("[9][*9][bksp]", 8),
        ("[9]", 9),
        ("[9][oct]", 11),
        ("[9][oct][oct]", 13),
        ("[9][/2][*9]", 36),
        ("[9][*9][/2]", 40),
        ("[9][9][/2]", 49),
        ("[9][*9]", 81),
        ("[9][*9][1->9]", 89),
        ("[9][9]", 99),
        ("[9][oct][9]", 119),
        ("[9][*9][oct]", 121),
        ("[9][9][oct]", 143),
        ("[9][*9][*9]", 729),
        ("[9][*9][9]", 819),
        ("[9][9][*9]", 891),
        ("[9][9][9]", 999),
    ];

    /// The number shown after pressing each of `buttons` in order, starting from
    /// the screen displaying `0`.
    fn press_all(buttons: &[Button]) -> u64 {
        buttons.iter().fold(0, |value, button| press_unlimited(button, value))
    }

    #[test]
    fn example() {
        // Each method listed in the puzzle text reaches its number...
        for (method, expected) in EXAMPLE_METHODS {
            assert_eq!(press_all(&parse_buttons(method)), expected, "{method}");
        }
        // ...and these are all the numbers reachable in at most three presses,
        // so their sum is 4268.
        let buttons = parse_buttons(EXAMPLE);
        assert_eq!(
            reachable(&buttons, 3),
            EXAMPLE_METHODS
                .iter()
                .map(|&(_, value)| value)
                .chain([0])
                .collect()
        );
        assert_eq!(part1(&buttons), 4268);
    }

    #[test]
    fn buttons_parse() {
        assert_eq!(
            parse_buttons(EXAMPLE),
            [
                Button::Append(9),
                Button::Multiply(9),
                Button::Divide(2),
                Button::Replace(1, 9),
                Button::Octal,
                Button::Backspace
            ]
        );
        // Labels are also recognised without whitespace between them, and
        // multi-digit numbers are allowed.
        assert_eq!(
            parse_buttons("[*11][/7][12->34]\n[oct][bksp][0]"),
            [
                Button::Multiply(11),
                Button::Divide(7),
                Button::Replace(12, 34),
                Button::Octal,
                Button::Backspace,
                Button::Append(0)
            ]
        );
    }

    #[test]
    #[should_panic(expected = "invalid number")]
    fn invalid_number_is_rejected() {
        parse_buttons("[*x]");
    }

    #[test]
    #[should_panic(expected = "would divide by zero")]
    fn division_by_zero_is_rejected() {
        parse_buttons("[/0]");
    }

    #[test]
    #[should_panic(expected = "unterminated button label")]
    fn unterminated_label_is_rejected() {
        parse_buttons("[9] [*7");
    }

    #[test]
    fn buttons_behave_as_described() {
        // (button, value shown before, value shown after), as described in
        // the puzzle text.
        let cases: [(&str, u64, u64); 13] = [
            ("[3]", 0, 3),
            ("[3]", 3, 33),
            ("[*11]", 0, 0),
            ("[*11]", 123, 1353),
            ("[/7]", 118, 16),
            ("[/7]", 16, 2),
            ("[1->8]", 101, 808),
            ("[0->8]", 0, 8),
            ("[oct]", 123, 173),
            ("[oct]", 173, 255),
            ("[bksp]", 26, 2),
            ("[bksp]", 2, 0),
            ("[bksp]", 0, 0),
        ];
        for (label, before, after) in cases {
            assert_eq!(
                press_unlimited(&parse_buttons(label)[0], before),
                after,
                "{label} on {before}"
            );
        }
    }

    #[test]
    fn zero_is_shown_without_leading_zeros() {
        // Appending to `0` replaces it rather than producing `03`...
        assert_eq!(press_all(&parse_buttons("[0][3]")), 3);
        assert_eq!(press_all(&parse_buttons("[3][0]")), 30);
        // ...and a display of `00` is the value `0`.
        assert_eq!(press_all(&parse_buttons("[1][1][1->0]")), 0);
        assert_eq!(press_all(&parse_buttons("[1][1][1->0][3]")), 3);
        assert_eq!(press_all(&parse_buttons("[1][1][1->0][0->8]")), 8);
    }

    /// A second way to list the reachable numbers: every sequence of at most
    /// `presses` buttons, applied in order from `0`.
    fn reachable_by_enumeration(buttons: &[Button], presses: usize) -> BTreeSet<u64> {
        let mut out = BTreeSet::from([0]);
        let mut sequences: Vec<Vec<Button>> = vec![Vec::new()];
        for _ in 0..presses {
            let mut longer = Vec::new();
            for sequence in &sequences {
                for button in buttons {
                    let mut next = sequence.clone();
                    next.push(button.clone());
                    out.insert(press_all(&next));
                    longer.push(next);
                }
            }
            sequences = longer;
        }
        out
    }

    /// The button lists checked by the tests: the example, one of every
    /// button kind with numbers that produce zeros and ones, one with only
    /// buttons that leave `0` alone, and none at all; plus the real input
    /// when the crate directory holds it.
    fn button_lists() -> Vec<Vec<Button>> {
        let mut lists = vec![
            parse_buttons(EXAMPLE),
            parse_buttons("[0] [1] [1->0] [0->1] [*0] [/1] [oct] [bksp]"),
            parse_buttons("[*7] [1->9]"),
            Vec::new(),
        ];
        if let Ok(input) = std::fs::read_to_string("inputs/day-05a.txt") {
            lists.push(parse_buttons(&input));
        }
        lists
    }

    #[test]
    fn methods_agree() {
        for buttons in button_lists() {
            for presses in 0..=4 {
                let by_levels = reachable(&buttons, presses);
                assert_eq!(
                    by_levels,
                    reachable_by_enumeration(&buttons, presses),
                    "{buttons:?} with {presses} presses"
                );
                // Every number is still reachable with one more press
                // allowed, and `0` always is reachable.
                let more = reachable(&buttons, presses + 1);
                assert!(more.is_superset(&by_levels));
                assert!(by_levels.contains(&0));
            }
        }
    }

    #[test]
    fn nothing_is_reachable_without_buttons() {
        assert_eq!(reachable(&[], 3), BTreeSet::from([0]));
        assert_eq!(part1(&[]), 0);
        // With no presses at all, only the initial `0` is shown.
        assert_eq!(reachable(&parse_buttons(EXAMPLE), 0), BTreeSet::from([0]));
        assert_eq!(reachable(&parse_buttons(EXAMPLE), 1), BTreeSet::from([0, 9]));
        assert_eq!(
            reachable(&parse_buttons(EXAMPLE), 2),
            BTreeSet::from([0, 4, 9, 11, 81, 99])
        );
    }

    #[test]
    fn part2_example() {
        // The sum of every number reachable with any number of presses on the
        // four-digit screen is 35332647.
        let buttons = parse_buttons(EXAMPLE);
        assert_eq!(part2(&buttons), 35332647);
        let all = reachable_ever(&buttons);
        // Nothing with a fifth digit is shown...
        assert!(all.iter().all(|value| *value <= SCREEN_MAX));
        // ...every number of the part 1 example is still among them...
        assert!(all.is_superset(&reachable(&buttons, 3)));
        // ...and pressing any button on a reachable number stays within them.
        for value in &all {
            for button in &buttons {
                assert!(all.contains(&press(button, *value)), "{button:?} on {value}");
            }
        }
    }

    #[test]
    fn four_digit_screen() {
        // The illustration in the puzzle text: `[*2]` takes `4096` to `8192`,
        // but has no effect on `8192`.
        let double = &parse_buttons("[*2]")[0];
        assert_eq!(press(double, 4096), 8192);
        assert_eq!(press(double, 8192), 8192);
        // Four digits still fit; a fifth means the button does nothing,
        // whatever the button.
        let cases: [(&str, u64, u64); 10] = [
            ("[9]", 999, 9999),
            ("[9]", 9999, 9999),
            ("[9]", 99999, 99999),
            ("[*11]", 909, 9999),
            ("[*11]", 9999, 9999),
            ("[oct]", 4095, 7777),
            ("[oct]", 4096, 4096),
            ("[1->11]", 11, 1111),
            ("[1->11]", 111, 111),
            ("[bksp]", 9999, 999),
        ];
        for (label, before, after) in cases {
            assert_eq!(press(&parse_buttons(label)[0], before), after, "{label} on {before}");
        }
        // A number that does not fit a `u64` is treated like one that needs
        // more than four digits.
        assert_eq!(press(&parse_buttons("[*10000000000000000000]")[0], 2), 2);
        // Without the limit, the same press is simply too large to show.
        assert!(parse_buttons("[*10000000000000000000]")[0].displayed(2).is_none());
    }

    /// A second way: mark `0` reachable, then press every button on every
    /// reachable number again and again until nothing new appears.
    fn reachable_by_sweep(buttons: &[Button]) -> BTreeSet<u64> {
        let mut reachable = vec![false; SCREEN_MAX as usize + 1];
        reachable[0] = true;
        loop {
            let mut changed = false;
            for value in 0..=SCREEN_MAX {
                if !reachable[value as usize] {
                    continue;
                }
                for button in buttons {
                    let shown = press(button, value) as usize;
                    changed |= !reachable[shown];
                    reachable[shown] = true;
                }
            }
            if !changed {
                break;
            }
        }
        (0..=SCREEN_MAX).filter(|value| reachable[*value as usize]).collect()
    }

    #[test]
    fn search_agrees_with_sweep() {
        for buttons in button_lists() {
            let found = reachable_ever(&buttons);
            assert_eq!(found, reachable_by_sweep(&buttons), "{buttons:?}");
            // The reachable numbers include `0`, never exceed four digits,
            // and are closed under the buttons.
            assert!(found.contains(&0));
            for value in &found {
                assert!(*value <= SCREEN_MAX);
                for button in &buttons {
                    assert!(found.contains(&press(button, *value)), "{button:?} on {value}");
                }
            }
            // With no presses at all, only `0` is shown, and with no buttons
            // only `0` can ever be shown.
            assert_eq!(part2(&[]), 0);
            // The sum over at most four digits cannot exceed the sum of all
            // four-digit numbers.
            let total: u64 = found.iter().sum();
            assert!(total <= (0..=SCREEN_MAX).sum::<u64>());
        }
    }
}
