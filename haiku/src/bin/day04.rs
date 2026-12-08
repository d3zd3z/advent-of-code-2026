//! Day 4: Perilous Pier.
//!
//! Part 1: for each barcode (with `?` wildcards), find the shortest instruction
//! sequence `k` such that repeating it reproduces every known colour. Sum the
//! minimal `k` over all barcodes.

use aoc::read_input;

/// Smallest instruction length `k` for one barcode. Position `j` of the output
/// takes colour `instr[j % k]`, so a length `k` is feasible exactly when, for
/// each residue class mod `k`, all known colours in that class agree.
fn min_instructions(barcode: &[u8]) -> usize {
    let len = barcode.len();
    if len == 0 {
        return 0;
    }
    (1..=len)
        .find(|&k| {
            let mut class = vec![None::<u8>; k];
            barcode.iter().enumerate().all(|(j, &c)| {
                if c == b'?' {
                    return true;
                }
                match class[j % k] {
                    None => {
                        class[j % k] = Some(c);
                        true
                    }
                    Some(prev) => prev == c,
                }
            })
        })
        .expect("k = len is always feasible")
}

fn part1(input: &str) -> u64 {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| min_instructions(l.as_bytes()) as u64)
        .sum()
}

/// Part 2: remove all whitespace (newlines) so the document becomes one long
/// barcode, then find its minimal instruction length.
fn part2(input: &str) -> u64 {
    let barcode: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    min_instructions(&barcode) as u64
}

fn main() {
    let input = read_input("inputs/day-04a.txt");
    println!("part 1: {}", part1(&input));
    println!("part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(min_instructions(b"rgbrgbrgbr"), 3);
        assert_eq!(min_instructions(b"?rv"), 2);
        assert_eq!(min_instructions(b"o??v???y"), 5);
        assert_eq!(min_instructions(b"??bg?v??"), 4);
        assert_eq!(min_instructions(b"??b?????"), 1);
        assert_eq!(min_instructions(b"???"), 1);
    }

    #[test]
    fn example_total() {
        let example = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n";
        assert_eq!(part1(example), 16);
    }

    #[test]
    fn example_part2() {
        let example = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r\n";
        assert_eq!(part2(example), 16);
    }
}
