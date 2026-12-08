//! Day 4: Perilous Pier
//!
//! The input is a list of damaged barcodes over six colors; `?` marks a color
//! that could not be read.
//!
//! The barcode printer repeats its list of instructions (one color each)
//! until the barcode is long enough. A list of `k` instructions therefore
//! determines the color at every position by that position's remainder
//! modulo `k`. Part 1 asks for the smallest total number of instructions that
//! reproduces every readable color of every barcode. Part 2 reveals that the
//! document is a single barcode broken across lines: the same question is
//! asked for the whole document with its whitespace removed.

use aoc::read_input;

/// The six colors a barcode is made of.
const COLORS: &[u8] = b"roygbv";

/// The list of barcodes, one per line. Within a barcode, `b'?'` marks an
/// illegible color; every other byte is one of `COLORS`.
type Barcodes = Vec<Vec<u8>>;

/// A byte of a barcode: `?`, or one of the six colors. Anything else is an
/// error.
fn barcode_byte(b: u8) -> u8 {
    match b {
        b'?' => b'?',
        b if COLORS.contains(&b) => b,
        _ => panic!("invalid barcode character {:?}", b as char),
    }
}

/// Parse the list of barcodes. Blank lines are ignored and trailing whitespace
/// is stripped from every line; any character other than the six colors and
/// `?` is an error.
fn parse_barcodes(input: &str) -> Barcodes {
    input
        .lines()
        .map(str::trim_end)
        .filter(|line| !line.is_empty())
        .map(|line| line.bytes().map(barcode_byte).collect())
        .collect()
}

/// Parse the document as a single barcode: the whole text with every
/// whitespace character (the stray newlines included) removed.
fn parse_single_barcode(input: &str) -> Vec<u8> {
    input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .map(barcode_byte)
        .collect()
}

/// Whether the printer, given `instructions`, reproduces every readable
/// color of `barcode`.
///
/// The instructions are repeated for as long as needed, so the color printed
/// at a position is the instruction at that position's remainder modulo the
/// number of instructions. Illegible positions match any color.
fn prints(instructions: &[u8], barcode: &[u8]) -> bool {
    let k = instructions.len();
    k > 0 && barcode.iter().enumerate().all(|(i, &c)| c == b'?' || c == instructions[i % k])
}

/// Whether some list of `k` instructions reproduces `barcode`.
///
/// Positions whose indices have the same remainder modulo `k` are all
/// printed by the same instruction, so the readable colors at those positions
/// must agree; illegible positions never matter. Conversely, a color chosen
/// for each such group of positions is a valid list of instructions.
fn can_print_with(k: usize, barcode: &[u8]) -> bool {
    (0..k).all(|r| {
        let mut color: Option<u8> = None;
        barcode.iter().skip(r).step_by(k).all(|&c| {
            match color {
                // The first readable color of the group fixes the instruction.
                None if c != b'?' => {
                    color = Some(c);
                    true
                }
                // An illegible position matches whatever is printed.
                None => true,
                // Any further readable color must agree with it.
                Some(seen) => c == b'?' || c == seen,
            }
        })
    })
}

/// A shortest list of instructions that reproduces every readable color of
/// `barcode`.
///
/// Instruction counts are tried from one upward; a list as long as the
/// barcode always works (each position gets its own instruction), and an
/// empty barcode needs no instructions. Each instruction prints all the
/// positions with one remainder modulo the list's length, so it is the one
/// readable color among them, or any color when none of them is readable.
fn shortest_instructions(barcode: &[u8]) -> Vec<u8> {
    let k = (1..=barcode.len())
        .find(|&k| can_print_with(k, barcode))
        .unwrap_or(0);
    (0..k)
        .map(|r| {
            barcode
                .iter()
                .skip(r)
                .step_by(k)
                .find(|&&c| c != b'?')
                .copied()
                .unwrap_or(COLORS[0])
        })
        .collect()
}

/// The fewest instructions that reproduce every readable color of `barcode`.
fn min_instructions(barcode: &[u8]) -> usize {
    shortest_instructions(barcode).len()
}

/// Part 1: the total number of instructions needed to reprint every barcode.
fn part1(barcodes: &Barcodes) -> u64 {
    barcodes
        .iter()
        .map(|barcode| min_instructions(barcode) as u64)
        .sum()
}

/// Part 2: the fewest instructions that reprint the whole document as a
/// single barcode.
fn part2(barcode: &[u8]) -> u64 {
    min_instructions(barcode) as u64
}

fn main() {
    let input = read_input("inputs/day-04a.txt");
    let barcodes = parse_barcodes(&input);

    // Log the size of the list and the distribution of instruction counts to
    // stderr, and check every list of instructions against the barcode it
    // replaces: each must reproduce all of its readable colors.
    let shortest = barcodes.iter().map(Vec::len).min().unwrap_or(0);
    let longest = barcodes.iter().map(Vec::len).max().unwrap_or(0);
    eprintln!(
        "{} barcodes, {shortest} to {longest} colors long",
        barcodes.len()
    );
    let mut histogram = vec![0u64; longest + 1];
    let mut reproduced = 0;
    for barcode in &barcodes {
        histogram[min_instructions(barcode)] += 1;
        reproduced += prints(&shortest_instructions(barcode), barcode) as usize;
    }
    eprintln!("instructions per barcode: {:?}", &histogram[1..]);
    eprintln!("{reproduced} barcodes reproduced by their instructions");

    let total = part1(&barcodes);
    println!("Part 1: {total}");

    // The same for the whole document read as one barcode.
    let single = parse_single_barcode(&input);
    let readable = single.iter().filter(|&&c| c != b'?').count();
    let instructions = shortest_instructions(&single);
    eprintln!(
        "single barcode: {} colors, {readable} readable; {} instructions reproduce it: {}",
        single.len(),
        instructions.len(),
        prints(&instructions, &single)
    );
    let fewest = part2(&single);
    println!("Part 2: {fewest}");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The example list of barcodes from the puzzle text.
    const EXAMPLE: &str = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n";

    /// A barcode as text, for assertion messages.
    fn show(barcode: &[u8]) -> std::borrow::Cow<'_, str> {
        String::from_utf8_lossy(barcode)
    }

    #[test]
    fn example_barcodes() {
        // (barcode, fewest instructions), as given in the puzzle text.
        let examples: [(&[u8], usize); 6] = [
            (b"rgbrgbrgbr", 3),
            (b"?rv", 2),
            (b"o??v???y", 5),
            (b"??bg?v??", 4),
            (b"??b?????", 1),
            (b"???", 1),
        ];
        for (barcode, k) in examples {
            let instructions = shortest_instructions(barcode);
            assert_eq!(instructions.len(), k, "{}", show(barcode));
            assert!(prints(&instructions, barcode), "{}", show(barcode));
        }
        // Each line of the example parses to its barcode...
        let parsed = parse_barcodes(EXAMPLE);
        assert_eq!(
            parsed,
            examples.iter().map(|(barcode, _)| barcode.to_vec()).collect::<Vec<_>>()
        );
        // ...and the total for the whole list is 16.
        assert_eq!(part1(&parsed), 16);
    }

    #[test]
    fn example_instructions_print_their_barcodes() {
        // (instructions, barcode): the instruction lists suggested in the
        // puzzle text reproduce every readable color of their barcodes.
        let samples: [(&[u8], &[u8]); 6] = [
            (b"rgb", b"rgbrgbrgbr"),
            (b"vr", b"?rv"),
            (b"ovyvo", b"o??v???y"),
            (b"bvbg", b"??bg?v??"),
            (b"b", b"??b?????"),
            (b"r", b"???"),
        ];
        for (instructions, barcode) in samples {
            assert!(prints(instructions, barcode), "{}", show(barcode));
        }
        // An instruction list that disagrees with a readable color does not.
        assert!(!prints(b"ov", b"?rv"));
        assert!(!prints(b"rgb", b"?rv"));
        assert!(!prints(b"rgbr", b"rgbrgbrgbr"));
    }

    #[test]
    fn barcodes_by_shape() {
        // (barcode, fewest instructions).
        let cases: [(&[u8], usize); 19] = [
            // Nothing to print.
            (b"", 0),
            // Nothing readable: any single instruction will do.
            (b"?", 1),
            (b"??", 1),
            (b"????????", 1),
            // One readable color throughout.
            (b"r", 1),
            (b"rr", 1),
            (b"?r?r?", 1),
            (b"?b?b?b?b?", 1),
            // Two colors that differ never share an instruction when they
            // are adjacent...
            (b"ro", 2),
            (b"?ro", 2),
            (b"ro?", 2),
            // ...but when they lie two apart, three instructions are needed.
            (b"r?o", 3),
            (b"r?v", 3),
            (b"r?o?o", 3),
            (b"r?o?r", 3),
            // Conflicts two apart and three apart rule out one, two and
            // three instructions.
            (b"r?oo", 4),
            (b"ro?g??", 4),
            // A barcode that repeats every three colors.
            (b"rgbrgbrgbr", 3),
            (b"rgbrgbrgbrgbrgb", 3),
        ];
        for (barcode, k) in cases {
            assert_eq!(min_instructions(barcode), k, "{}", show(barcode));
        }
    }

    #[test]
    fn surrounding_whitespace_is_ignored() {
        // Blank lines and trailing whitespace (such as a final newline or a
        // carriage return) are tolerated.
        assert_eq!(part1(&parse_barcodes("\n?rv  \n???\n\n")), 3);
        assert_eq!(part1(&parse_barcodes("?rv\r\n???\r\n")), 3);
        assert_eq!(parse_barcodes("\n\n").len(), 0);
    }

    #[test]
    #[should_panic(expected = "invalid barcode character")]
    fn unknown_character_is_rejected() {
        parse_barcodes("rg?x");
    }

    #[test]
    #[should_panic(expected = "invalid barcode character")]
    fn uppercase_color_is_rejected() {
        parse_barcodes("rR");
    }

    /// The part 2 example: a document that is one barcode split across
    /// lines.
    const EXAMPLE_2: &str = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r\n";

    /// The same barcode with its newlines removed, as given in the puzzle
    /// text.
    const EXAMPLE_2_BARCODE: &[u8] =
        b"rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";

    #[test]
    fn part2_example() {
        // Removing the whitespace gives the long barcode from the puzzle text,
        // which is the document's barcodes joined together.
        let single = parse_single_barcode(EXAMPLE_2);
        assert_eq!(single, EXAMPLE_2_BARCODE);
        let joined: Vec<u8> = parse_barcodes(EXAMPLE_2).into_iter().flatten().collect();
        assert_eq!(joined, single);
        // The fewest instructions that reproduce it is 16...
        let instructions = shortest_instructions(&single);
        assert_eq!(instructions.len(), 16);
        assert_eq!(part2(&single), 16);
        // ...and the list suggested in the puzzle text works, too.
        assert!(prints(b"rrovbrgogryybvro", &single));
    }

    #[test]
    fn every_whitespace_character_is_removed() {
        // The document's newlines go, and so does any other whitespace.
        assert_eq!(parse_single_barcode("r?o\n?vr\n"), b"r?o?vr".to_vec());
        assert_eq!(parse_single_barcode(" r?\to \r\n?vr \n"), b"r?o?vr".to_vec());
        assert_eq!(parse_single_barcode("\n\n").len(), 0);
        // The part 1 example is 40 colors long once joined.
        assert_eq!(parse_single_barcode(EXAMPLE).len(), 40);
    }

    #[test]
    #[should_panic(expected = "invalid barcode character")]
    fn unknown_character_in_single_barcode_is_rejected() {
        parse_single_barcode("rg\n?x");
    }

    /// A fourth way, suited to long barcodes: by every distance at once.
    /// Two readable colors that differ make every instruction count that
    /// divides the distance between them unusable, so each distance is
    /// checked for such a pair, and a usable count is one with no conflict at
    /// any multiple of it.
    fn min_instructions_by_sieve(barcode: &[u8]) -> usize {
        let n = barcode.len();
        // A readable color as one bit; an illegible color as all of them, so
        // that it never conflicts with anything.
        let masks: Vec<u8> = barcode
            .iter()
            .map(|&c| {
                if c == b'?' {
                    0x3F
                } else {
                    1 << COLORS.iter().position(|&color| color == c).unwrap()
                }
            })
            .collect();
        // Two colors `d` apart conflict exactly when their bits are disjoint.
        let mut conflict = vec![false; n];
        for d in 1..n {
            conflict[d] = masks[..n - d]
                .iter()
                .zip(&masks[d..])
                .any(|(&a, &b)| a & b == 0);
        }
        (1..=n)
            .find(|&k| !(k..n).step_by(k).any(|d| conflict[d]))
            .unwrap_or(0)
    }

    /// A second way to find the same minimum: by distances. Two readable
    /// colors that differ forbid every instruction count that divides the
    /// distance between their positions, since such a count gives both
    /// positions the same instruction.
    fn min_instructions_by_distances(barcode: &[u8]) -> usize {
        let n = barcode.len();
        (1..=n)
            .find(|&k| {
                (0..n).all(|i| {
                    (i + 1..n).all(|j| {
                        barcode[i] == b'?'
                            || barcode[j] == b'?'
                            || barcode[i] == barcode[j]
                            || (j - i) % k != 0
                    })
                })
            })
            .unwrap_or(0)
    }

    /// A third way: print every possible list of instructions of each length,
    /// shortest first, and keep the first that matches. Far too slow for long
    /// barcodes in bulk, but it follows the definition directly.
    fn min_instructions_by_enumeration(barcode: &[u8]) -> usize {
        let mut instructions = Vec::new();
        for k in 1..=barcode.len() {
            instructions.resize(k, b'r');
            // Try every combination of colors, counting in base six.
            for mut code in 0..6usize.pow(k as u32) {
                for slot in instructions.iter_mut() {
                    *slot = COLORS[code % 6];
                    code /= 6;
                }
                if prints(&instructions, barcode) {
                    return k;
                }
            }
        }
        0
    }

    /// A tiny deterministic random number generator (xorshift64).
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            self.0 = x;
            x
        }
    }

    #[test]
    fn methods_agree_on_random_barcodes() {
        let mut rng = Rng(0x2545_F491_4F6C_DD1D);
        for _ in 0..500 {
            // Barcodes of up to eight colors, from mostly illegible to fully
            // readable.
            let len = 1 + (rng.next() % 8) as usize;
            let illegible = [20, 50, 90][(rng.next() % 3) as usize];
            let barcode: Vec<u8> = (0..len)
                .map(|_| {
                    if rng.next() % 100 < illegible {
                        b'?'
                    } else {
                        COLORS[(rng.next() % 6) as usize]
                    }
                })
                .collect();

            let instructions = shortest_instructions(&barcode);
            let k = instructions.len();
            assert!(prints(&instructions, &barcode), "{}", show(&barcode));
            assert_eq!(min_instructions_by_distances(&barcode), k, "{}", show(&barcode));
            assert_eq!(min_instructions_by_enumeration(&barcode), k, "{}", show(&barcode));
            assert_eq!(min_instructions_by_sieve(&barcode), k, "{}", show(&barcode));
            // Any barcode needs at least one instruction, and its own colors
            // are always a valid list of instructions.
            assert!(k >= 1 && k <= len, "{}", show(&barcode));
        }
    }

    #[test]
    fn methods_agree_on_real_input() {
        // Skipped when the puzzle input is not next to the crate (tests run
        // from there).
        let Ok(input) = std::fs::read_to_string("inputs/day-04a.txt") else {
            return;
        };
        let barcodes = parse_barcodes(&input);
        for barcode in &barcodes {
            let instructions = shortest_instructions(barcode);
            let k = instructions.len();
            assert!(prints(&instructions, barcode), "{}", show(barcode));
            assert_eq!(min_instructions_by_distances(barcode), k, "{}", show(barcode));
            assert_eq!(min_instructions_by_enumeration(barcode), k, "{}", show(barcode));
            assert_eq!(min_instructions_by_sieve(barcode), k, "{}", show(barcode));
        }
    }

    #[test]
    fn part2_agrees_with_sieve_on_real_input() {
        // Skipped when the puzzle input is not next to the crate.
        let Ok(input) = std::fs::read_to_string("inputs/day-04a.txt") else {
            return;
        };
        let single = parse_single_barcode(&input);
        // The single barcode is as long as all of the document's lines put
        // together.
        let lines = parse_barcodes(&input);
        assert_eq!(single.len(), lines.iter().map(Vec::len).sum::<usize>());

        let instructions = shortest_instructions(&single);
        assert!(prints(&instructions, &single));
        assert_eq!(part2(&single), instructions.len() as u64);
        // Every shorter list of instructions has a conflict somewhere.
        assert_eq!(min_instructions_by_sieve(&single), instructions.len());
    }
}

