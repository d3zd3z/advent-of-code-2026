use std::collections::HashSet;

enum Btn {
    Append(String),
    Mul(u128),
    Div(u128),
    Rep(String, String),
    Oct,
    Bksp,
}

fn parse(input: &str) -> Vec<Btn> {
    input
        .split_whitespace()
        .map(|t| {
            let t = t.trim_start_matches('[').trim_end_matches(']');
            if t == "oct" {
                Btn::Oct
            } else if t == "bksp" {
                Btn::Bksp
            } else if let Some(r) = t.strip_prefix('*') {
                Btn::Mul(r.parse().unwrap())
            } else if let Some(r) = t.strip_prefix('/') {
                Btn::Div(r.parse().unwrap())
            } else if let Some((a, b)) = t.split_once("->") {
                Btn::Rep(a.to_string(), b.to_string())
            } else {
                Btn::Append(t.to_string())
            }
        })
        .collect()
}

fn press(v: u128, b: &Btn) -> Option<u128> {
    match b {
        Btn::Append(a) => format!("{}{}", if v == 0 { String::new() } else { v.to_string() }, a).parse().ok(),
        Btn::Mul(a) => v.checked_mul(*a),
        Btn::Div(a) => Some(v / a),
        Btn::Rep(a, b) => v.to_string().replace(a.as_str(), b).parse().ok(),
        Btn::Oct => format!("{:o}", v).parse().ok(),
        Btn::Bksp => Some(v / 10),
    }
}

fn part1(input: &str) -> u128 {
    let btns = parse(input);
    let mut seen: HashSet<u128> = HashSet::new();
    seen.insert(0);
    let mut frontier = vec![0u128];
    for _ in 0..3 {
        let mut next = Vec::new();
        for &v in &frontier {
            for b in &btns {
                if let Some(n) = press(v, b) {
                    if seen.insert(n) {
                        next.push(n);
                    }
                }
            }
        }
        frontier = next;
    }
    seen.iter().sum()
}

fn part2(input: &str) -> u128 {
    let btns = parse(input);
    let mut seen: HashSet<u128> = HashSet::new();
    seen.insert(0);
    let mut stack = vec![0u128];
    while let Some(v) = stack.pop() {
        for b in &btns {
            if let Some(n) = press(v, b) {
                if n < 10000 && seen.insert(n) {
                    stack.push(n);
                }
            }
        }
    }
    seen.iter().sum()
}

fn main() {
    let path = std::env::args().nth(1).expect("input path");
    let input = std::fs::read_to_string(path).unwrap();
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    #[test]
    fn example() {
        assert_eq!(super::part1("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    }

    #[test]
    fn example2() {
        assert_eq!(super::part2("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
    }
}
