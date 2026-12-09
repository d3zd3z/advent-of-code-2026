//! Day 4: Perilous Pier — repair damaged barcodes by finding the shortest
//! repeating instruction sequence that matches every legible color.
//! Part 1 treats each line as a barcode; part 2 joins all lines into one
//! giant barcode.

/// Fewest instructions to reprint one barcode.
///
/// Instructions of length `p` are repeated (and truncated) to the barcode
/// length, so position `i` gets the color of instruction `i % p`. A length
/// `p` works iff each residue class mod `p` contains at most one distinct
/// known color (`?` positions are free). Try `p = 1, 2, ...`; `p = n` always
/// works since every position then has its own instruction.
fn min_instructions(barcode: &[u8]) -> usize {
    let n = barcode.len();
    for p in 1..=n {
        let mut colors = vec![0u8; p]; // 0 = not yet assigned
        let ok = barcode.iter().enumerate().all(|(i, &c)| {
            if c == b'?' {
                return true;
            }
            let slot = &mut colors[i % p];
            if *slot == 0 {
                *slot = c;
                true
            } else {
                *slot == c
            }
        });
        if ok {
            return p;
        }
    }
    n.max(1)
}

fn part1(input: &str) -> u64 {
    input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| min_instructions(l.as_bytes()) as u64)
        .sum()
}

/// Fewest instructions for one giant barcode, via forbidden differences.
///
/// Period `p` fails iff two known positions `i`, `j` with *different* colors
/// share a residue mod `p`, i.e. `p` divides `|i - j|`. Mark every such
/// difference, then take the smallest `p` none of whose multiples is marked.
/// `p = n` always works (all differences are `< n`).
fn min_instructions_giant(barcode: &[u8]) -> usize {
    let n = barcode.len();
    let colors = b"roygbv";
    let positions: Vec<Vec<usize>> = colors
        .iter()
        .map(|&c| {
            barcode
                .iter()
                .enumerate()
                .filter(|&(_, &b)| b == c)
                .map(|(i, _)| i)
                .collect()
        })
        .collect();

    let mut forbidden = vec![false; n];
    for a in 0..colors.len() {
        for b in (a + 1)..colors.len() {
            for &i in &positions[a] {
                for &j in &positions[b] {
                    forbidden[i.abs_diff(j)] = true;
                }
            }
        }
    }

    (1..=n)
        .find(|&p| !(p..n).step_by(p).any(|d| forbidden[d]))
        .unwrap_or(n)
}

fn part2(input: &str) -> usize {
    let barcode: Vec<u8> = input
        .lines()
        .filter(|l| !l.is_empty())
        .flat_map(|l| l.as_bytes().iter().copied())
        .collect();
    min_instructions_giant(&barcode)
}

fn main() {
    let input = aoc::read_input("inputs/day-04a.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";

    #[test]
    fn example_barcodes() {
        let expected = [3, 2, 5, 4, 1, 1];
        for (line, &want) in EXAMPLE.lines().zip(&expected) {
            assert_eq!(min_instructions(line.as_bytes()), want, "barcode {line}");
        }
    }

    #[test]
    fn example_total() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(min_instructions(b"r"), 1);
        assert_eq!(min_instructions(b"??"), 1);
        assert_eq!(min_instructions(b"rrrr"), 1);
        assert_eq!(min_instructions(b"rgb"), 3);
        assert_eq!(min_instructions(b"r?g?b?"), 3);
        // Known colors clash in every small period: only full length works.
        assert_eq!(min_instructions(b"ry"), 2);
        assert_eq!(min_instructions(b"r?y"), 3);
    }

    const EXAMPLE2: &str = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";
    const EXAMPLE2_JOINED: &str =
        "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";

    #[test]
    fn example2_joins_correctly() {
        let joined: String = EXAMPLE2.lines().collect();
        assert_eq!(joined, EXAMPLE2_JOINED);
    }

    #[test]
    fn example2_total() {
        assert_eq!(part2(EXAMPLE2), 16);
    }

    #[test]
    fn example2_instructions_match() {
        // The puzzle says `rrovbrgogryybvro` (16 instructions) works.
        let instr = b"rrovbrgogryybvro";
        for (i, &c) in EXAMPLE2_JOINED.as_bytes().iter().enumerate() {
            if c != b'?' {
                assert_eq!(instr[i % instr.len()], c, "position {i}");
            }
        }
    }

    /// Cross-check the difference-based method against the brute-force
    /// period scan from part 1, on both examples and the real input.
    #[test]
    fn cross_check_giant() {
        for input in [EXAMPLE, EXAMPLE2, include_str!("../../inputs/day-04a.txt")] {
            let barcode: Vec<u8> = input
                .lines()
                .filter(|l| !l.is_empty())
                .flat_map(|l| l.as_bytes().iter().copied())
                .collect();
            assert_eq!(
                min_instructions_giant(&barcode),
                min_instructions(&barcode)
            );
        }
    }
}