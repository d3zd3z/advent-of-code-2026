fn period(s: &[u8]) -> usize {
    let n = s.len();
    for p in 1..=n {
        let mut c = vec![b'?'; p];
        let mut ok = true;
        for (i, &ch) in s.iter().enumerate() {
            if ch == b'?' { continue; }
            let slot = &mut c[i % p];
            if *slot == b'?' { *slot = ch; } else if *slot != ch { ok = false; break; }
        }
        if ok { return p; }
    }
    1
}

fn part1(input: &str) -> usize {
    input.lines().filter(|l| !l.trim().is_empty()).map(|l| period(l.trim().as_bytes())).sum()
}

fn part2(input: &str) -> usize {
    let s: String = input.split_whitespace().collect();
    period(s.as_bytes())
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
        assert_eq!(super::part1("rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n"), 16);
    }
    #[test]
    fn example2() {
        assert_eq!(super::part2("rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r\n"), 16);
    }
}
