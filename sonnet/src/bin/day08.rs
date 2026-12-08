fn extend(seed: &str, start: usize, len: usize) -> String {
    let mut s: Vec<u8> = seed.bytes().collect();
    let need = start - 1 + len;
    let mut n = 1;
    while s.len() < need {
        let seg: Vec<u8> = s[n - 1..n - 1 + n].iter().rev().cloned().collect();
        s.extend(seg);
        n += 1;
    }
    String::from_utf8(s[start - 1..start - 1 + len].to_vec()).unwrap()
}

// Character at 0-based position p of the infinite extended string.
// After step k the length is l0 + k(k+1)/2; position p lies in the block
// appended by the smallest k whose length exceeds p, and maps back to an
// earlier position (the block is a reversed copy of k letters at index k-1).
fn char_at(seed: &[u8], mut p: u128) -> u8 {
    let l0 = seed.len() as u128;
    loop {
        if p < l0 {
            return seed[p as usize];
        }
        let t = p - l0;
        let mut k = ((2.0 * t as f64).sqrt() as u128).saturating_sub(2).max(1);
        while k * (k + 1) / 2 <= t {
            k += 1;
        }
        while k > 1 && (k - 1) * k / 2 > t {
            k -= 1;
        }
        let prev = l0 + (k - 1) * k / 2;
        let j = p - prev;
        p = 2 * k - 2 - j;
    }
}

fn parse(input: &str) -> (&str, usize, usize) {
    let mut seed = "";
    let (mut start, mut len) = (0, 0);
    for l in input.lines() {
        if let Some((k, v)) = l.split_once(':') {
            let v = v.trim();
            match k.trim() {
                "Seed" => seed = v,
                "Password start" => start = v.parse().unwrap(),
                "Password length" => len = v.parse().unwrap(),
                _ => {}
            }
        }
    }
    (seed, start, len)
}

fn solve(input: &str) -> String {
    let (seed, start, len) = parse(input);
    extend(seed, start, len)
}

fn solve2(input: &str) -> String {
    let (seed, start, len) = parse(input);
    (0..len as u128)
        .map(|i| char_at(seed.as_bytes(), start as u128 - 1 + 100000000000000 + i) as char)
        .collect()
}

fn main() {
    let path = std::env::args().nth(1).expect("input path");
    let input = std::fs::read_to_string(path).unwrap();
    println!("Part 1: {}", solve(&input));
    println!("Part 2: {}", solve2(&input));
}

#[cfg(test)]
mod tests {
    #[test]
    fn example() {
        assert_eq!(super::extend("abcde", 60, 8), "dceacbed");
    }

    #[test]
    fn example2() {
        let s: String = (0..8u128)
            .map(|i| super::char_at(b"abcde", 100000000000059 + i) as char)
            .collect();
        assert_eq!(s, "edebcaac");
        let b = super::extend("abcde", 1, 3000);
        for i in 0..3000 {
            assert_eq!(super::char_at(b"abcde", i as u128) as char, b.as_bytes()[i] as char);
        }
    }
}
