//! Day 4: Perilous Pier
//!
//! Each barcode is a pattern of known colors (`r`, `o`, `y`, `g`, `b`, `v`)
//! and unknown positions (`?`). The printer repeats a fixed instruction
//! sequence until the barcode's length is reached, so the barcode is
//! producible with `k` instructions iff all known colors that share the same
//! position modulo `k` are equal (unknown positions can take any color).
//! The answer per barcode is the smallest such `k`; sum over all barcodes.

/// Fewest instructions needed to reproduce a single barcode.
fn min_instructions(barcode: &str) -> usize {
    let chars: Vec<char> = barcode.chars().collect();
    let n = chars.len();
    'period: for k in 1..=n.max(1) {
        // Every residue class mod k must see at most one known color.
        for r in 0..k.min(n) {
            let mut known = None;
            for &c in chars.iter().skip(r).step_by(k) {
                if c == '?' {
                    continue;
                }
                match known {
                    None => known = Some(c),
                    Some(prev) if prev != c => continue 'period,
                    _ => {}
                }
            }
        }
        return k;
    }
    n
}

/// Fewest instructions for one (possibly very long) barcode.
///
/// A period `k` works iff it does not divide the distance between any two
/// known positions with different colors. Collect those conflict distances,
/// then the answer is the smallest `k` having no conflict distance among its
/// multiples (found sieve-style in O(n log n)).
fn min_instructions_long(barcode: &str) -> usize {
    let chars: Vec<char> = barcode.chars().collect();
    let n = chars.len();
    let known: Vec<(usize, char)> = chars
        .iter()
        .enumerate()
        .filter(|&(_, c)| *c != '?')
        .map(|(i, &c)| (i, c))
        .collect();

    // conflict[d] = some pair of known positions `d` apart has different colors.
    let mut conflict = vec![false; n + 1];
    for a in 0..known.len() {
        let (i, ci) = known[a];
        for &(j, cj) in &known[a + 1..] {
            if ci != cj {
                conflict[j - i] = true;
            }
        }
    }

    'period: for k in 1..=n.max(1) {
        let mut m = k;
        while m <= n {
            if conflict[m] {
                continue 'period;
            }
            m += k;
        }
        return k;
    }
    n
}

/// Total number of instructions required to reprint every barcode.
fn part1(list: &str) -> u64 {
    list.lines()
        .filter(|line| !line.is_empty())
        .map(|line| min_instructions(line) as u64)
        .sum()
}

/// Instructions required to reprint the single barcode obtained by removing
/// all newlines from the document.
fn part2(list: &str) -> u64 {
    let barcode: String = list.chars().filter(|c| !c.is_whitespace()).collect();
    min_instructions_long(&barcode) as u64
}

fn main() {
    let input = aoc::read_input("inputs/day-04a.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_barcodes() {
        assert_eq!(min_instructions("rgbrgbrgbr"), 3);
        assert_eq!(min_instructions("?rv"), 2);
        assert_eq!(min_instructions("o??v???y"), 5);
        assert_eq!(min_instructions("??bg?v??"), 4);
        assert_eq!(min_instructions("??b?????"), 1);
        assert_eq!(min_instructions("???"), 1);
    }

    #[test]
    fn example_total() {
        let list = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
        assert_eq!(part1(list), 16);
    }

    #[test]
    fn part2_example() {
        let list = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";
        assert_eq!(part2(list), 16);
    }

    #[test]
    fn implementations_agree() {
        let barcodes = [
            "rgbrgbrgbr",
            "?rv",
            "o??v???y",
            "??bg?v??",
            "??b?????",
            "???",
            "roygbv",
            "????????",
            "r?r?r?r",
            "r?g",
            "ab", // not real colors, still handled uniformly
        ];
        for barcode in barcodes {
            assert_eq!(
                min_instructions(barcode),
                min_instructions_long(barcode),
                "barcode: {barcode}"
            );
        }
    }
}
