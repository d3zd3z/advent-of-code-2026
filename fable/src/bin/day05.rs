use std::collections::HashSet;

#[derive(Debug, Clone)]
enum Button {
    Append(String),
    Mul(u128),
    Div(u128),
    Replace(String, String),
    Oct,
    Bksp,
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|tok| {
            let s = tok.trim_start_matches('[').trim_end_matches(']');
            if s == "oct" {
                Button::Oct
            } else if s == "bksp" {
                Button::Bksp
            } else if let Some(r) = s.strip_prefix('*') {
                Button::Mul(r.parse().unwrap())
            } else if let Some(r) = s.strip_prefix('/') {
                Button::Div(r.parse().unwrap())
            } else if let Some((a, b)) = s.split_once("->") {
                Button::Replace(a.to_string(), b.to_string())
            } else {
                assert!(s.chars().all(|c| c.is_ascii_digit()), "bad button {tok}");
                Button::Append(s.to_string())
            }
        })
        .collect()
}

fn to_num(s: &str) -> u128 {
    if s.is_empty() { 0 } else { s.parse().unwrap() }
}

fn press(b: &Button, v: u128) -> u128 {
    match b {
        Button::Append(a) => {
            if v == 0 {
                to_num(a)
            } else {
                to_num(&format!("{v}{a}"))
            }
        }
        Button::Mul(a) => v * a,
        Button::Div(a) => v / a,
        Button::Replace(a, b) => to_num(&v.to_string().replace(a.as_str(), b)),
        Button::Oct => to_num(&format!("{v:o}")),
        Button::Bksp => v / 10,
    }
}

fn reachable(buttons: &[Button], presses: usize) -> HashSet<u128> {
    let mut seen: HashSet<u128> = HashSet::from([0]);
    let mut frontier = vec![0u128];
    for _ in 0..presses {
        let mut next = Vec::new();
        for &v in &frontier {
            for b in buttons {
                let n = press(b, v);
                if seen.insert(n) {
                    next.push(n);
                }
            }
        }
        frontier = next;
    }
    seen
}

fn part1(input: &str) -> u128 {
    reachable(&parse(input), 3).iter().sum()
}

/// Part 2: any number of presses, but a press whose result would need more
/// than four digits does nothing.
fn part2(input: &str) -> u128 {
    let buttons = parse(input);
    let mut seen: HashSet<u128> = HashSet::from([0]);
    let mut stack = vec![0u128];
    while let Some(v) = stack.pop() {
        for b in &buttons {
            let n = press(b, v);
            if n <= 9999 && seen.insert(n) {
                stack.push(n);
            }
        }
    }
    seen.iter().sum()
}

fn main() {
    let path = std::env::args().nth(1).expect("input path");
    let input = std::fs::read_to_string(path).unwrap();
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example1() {
        assert_eq!(part1("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    }

    #[test]
    fn example2() {
        assert_eq!(part2("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
    }

    #[test]
    fn ops() {
        assert_eq!(press(&Button::Replace("1".into(), "8".into()), 101), 808);
        assert_eq!(press(&Button::Replace("0".into(), "8".into()), 0), 8);
        assert_eq!(press(&Button::Oct, 123), 173);
        assert_eq!(press(&Button::Div(7), 118), 16);
    }
}
