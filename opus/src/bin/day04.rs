//! Day 4: Perilous Pier.

fn barcodes(input: &str) -> impl Iterator<Item = &[u8]> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::as_bytes)
}

/// Is `p` a valid instruction length for `code`? Every residue class mod `p`
/// must contain at most one distinct known (non-`?`) color.
fn period_fits(code: &[u8], p: usize) -> bool {
    (0..p).all(|r| {
        let mut seen = None;
        code.iter().skip(r).step_by(p).all(|&c| {
            if c == b'?' {
                return true;
            }
            match seen {
                None => {
                    seen = Some(c);
                    true
                }
                Some(s) => s == c,
            }
        })
    })
}

/// Fewest instructions needed to print `code`: the smallest fitting period.
/// The full length always fits; an empty or all-`?` code needs one.
fn min_instructions(code: &[u8]) -> usize {
    (1..=code.len().max(1))
        .find(|&p| period_fits(code, p))
        .unwrap()
}

fn part1(input: &str) -> usize {
    barcodes(input).map(min_instructions).sum()
}

/// Faster single-pass check used for the long barcode: one slot per residue.
fn period_fits_fast(code: &[u8], p: usize, slots: &mut Vec<u8>) -> bool {
    slots.clear();
    slots.resize(p, b'?');
    let mut r = 0;
    for &c in code {
        if c != b'?' {
            let s = &mut slots[r];
            if *s == b'?' {
                *s = c;
            } else if *s != c {
                return false;
            }
        }
        r += 1;
        if r == p {
            r = 0;
        }
    }
    true
}

/// Join all lines into a single barcode and find its smallest fitting period.
fn part2(input: &str) -> usize {
    let code: Vec<u8> = barcodes(input).flatten().copied().collect();
    let mut slots = Vec::new();
    (1..=code.len().max(1))
        .find(|&p| period_fits_fast(&code, p, &mut slots))
        .unwrap()
}

fn main() {
    let input = aoc::read_input("inputs/day-04a.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n";

    #[test]
    fn example_each() {
        let got: Vec<usize> = barcodes(EXAMPLE).map(min_instructions).collect();
        assert_eq!(got, vec![3, 2, 5, 4, 1, 1]);
    }

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    const EXAMPLE2: &str = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r\n";

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE2), 16);
    }

    #[test]
    fn fast_matches_slow() {
        let mut slots = Vec::new();
        for code in barcodes(EXAMPLE).chain(barcodes(EXAMPLE2)) {
            for p in 1..=code.len() {
                assert_eq!(period_fits(code, p), period_fits_fast(code, p, &mut slots));
            }
        }
    }
}
