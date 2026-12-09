//! Day 4: Perilous Pier.
//! Part 1: for each barcode, find the fewest printer instructions that
//!         reproduce it; sum over all barcodes.
//! Part 2: the document is actually one long barcode (newlines removed);
//!         find the fewest instructions for it.

use aoc::read_input;

/// Fewest instructions needed so that repeating them reproduces `barcode`
/// (matching every known color; `?` may be any color).
///
/// With an instruction sequence of length `l`, position `i` of the printed
/// barcode comes from instruction `i % l`. So `l` works iff every residue
/// class mod `l` contains at most one distinct known color.
fn min_instructions(barcode: &str) -> usize {
    let chars: Vec<char> = barcode.chars().collect();
    let n = chars.len();
    for l in 1..=n {
        let mut seen: Vec<Option<char>> = vec![None; l];
        let mut ok = true;
        for (i, &c) in chars.iter().enumerate() {
            if c == '?' {
                continue;
            }
            let r = i % l;
            match seen[r] {
                None => seen[r] = Some(c),
                Some(p) if p == c => {}
                Some(_) => {
                    ok = false;
                    break;
                }
            }
        }
        if ok {
            return l;
        }
    }
    // l = n always works (instructions can copy the barcode verbatim).
    unreachable!()
}

/// Remove all newlines (and surrounding whitespace) to get one long barcode.
fn join_barcodes(input: &str) -> String {
    input
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect()
}

fn part1(input: &str) -> usize {
    input
        .lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .map(min_instructions)
        .sum()
}

fn part2(input: &str) -> usize {
    min_instructions(&join_barcodes(input))
}

#[test]
fn part1_example() {
    let example = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
    assert_eq!(min_instructions("rgbrgbrgbr"), 3);
    assert_eq!(min_instructions("?rv"), 2);
    assert_eq!(min_instructions("o??v???y"), 5);
    assert_eq!(min_instructions("??bg?v??"), 4);
    assert_eq!(min_instructions("??b?????"), 1);
    assert_eq!(min_instructions("???"), 1);
    assert_eq!(part1(example), 16);
}

#[test]
fn part2_example() {
    let example = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
    assert_eq!(
        join_barcodes(example),
        "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
    );
    assert_eq!(part2(example), 16);
}

fn main() {
    let input = read_input("inputs/day-04a.txt");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}
