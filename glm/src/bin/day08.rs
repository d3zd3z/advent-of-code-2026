//! Day 8: Word Pass
//!
//! The pass password is read from a long string that is grown from a short
//! *seed*: on step N, the N letters starting at the Nth letter of the current
//! string are appended in reverse order. Part 1 asks for the letters at a
//! given place of the string once it is long enough to hold them. Part 2
//! moves that place 100000000000000 letters further along, far beyond what
//! can be grown.
//!
//! Part 1 grows the string step by step. Every letter can also be found
//! without growing the string: a letter appended by step N is a copy of an
//! earlier letter, so each letter is followed back through the copies to the
//! seed. That checks part 1 letter by letter and solves part 2.

use aoc::read_input;

/// How much part 2 adds to the password start.
const OFFSET: usize = 100_000_000_000_000;

/// Places of letters in the string, counted from 0.
type Places = std::ops::Range<usize>;

/// The puzzle parameters.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Params {
    /// The starting point of the string extension algorithm.
    seed: String,
    /// The place of the first password letter, counted from 1.
    start: usize,
    /// The number of letters in the password.
    length: usize,
}

impl Params {
    /// Parses the `Seed:`, `Password start:` and `Password length:` lines.
    fn parse(text: &str) -> Self {
        let number = |key: &str, value: &str| {
            value
                .parse::<usize>()
                .unwrap_or_else(|e| panic!("invalid {key} {value:?}: {e}"))
        };
        let mut seed = None;
        let mut start = None;
        let mut length = None;
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let (key, value) = line
                .split_once(':')
                .unwrap_or_else(|| panic!("malformed parameter line {line:?}"));
            let value = value.trim();
            match key.trim() {
                "Seed" => seed = Some(value.to_string()),
                "Password start" => start = Some(number("Password start", value)),
                "Password length" => length = Some(number("Password length", value)),
                _ => panic!("unknown parameter {key:?}"),
            }
        }
        let start = start.expect("missing Password start");
        assert!(start >= 1, "the password start counts from 1");
        Params {
            seed: seed.expect("missing Seed"),
            start,
            length: length.expect("missing Password length"),
        }
    }

    /// The places of the password letters in the string, counted from 0.
    fn password_positions(&self) -> Places {
        self.start - 1..self.start - 1 + self.length
    }

    /// The parameters of part 2: the same seed and length, with the password
    /// moved [`OFFSET`] letters further along the string.
    fn shifted(&self) -> Self {
        Params {
            start: self.start + OFFSET,
            ..self.clone()
        }
    }
}

/// The string grown from a seed by the extension algorithm.
#[derive(Debug, Clone)]
struct Word {
    /// The seed, which is the start of the string.
    seed: Vec<char>,
    /// The whole string so far: the seed followed by the letters appended
    /// by the steps completed so far.
    letters: Vec<char>,
    /// The number of steps completed so far.
    steps: usize,
}

impl Word {
    /// A string that has not been extended yet. A single letter cannot be
    /// extended: step 2 would need three letters and finds only two.
    fn new(seed: &str) -> Self {
        let seed: Vec<char> = seed.chars().collect();
        assert!(seed.len() >= 2, "a seed of {seed:?} cannot be extended");
        Word {
            letters: seed.clone(),
            seed,
            steps: 0,
        }
    }

    /// The number of letters in a string grown from a seed of `seed_len`
    /// letters after `steps` steps: step N appends N letters.
    fn len_after(seed_len: usize, steps: usize) -> usize {
        seed_len + steps * (steps + 1) / 2
    }

    /// The step that appended the letter at `pos` (counted from 0), which
    /// must lie beyond the seed: the first step after which the string is
    /// long enough to hold it.
    fn step_of(seed_len: usize, pos: usize) -> usize {
        assert!(pos >= seed_len, "the letter at {pos} is part of the seed");
        let appended = (pos - seed_len) as u128;
        // Whether the string is still too short after `n` steps to hold the
        // letter (in 128 bits, so that n(n+1) cannot overflow).
        let too_short = |n: usize| (n as u128) * (n as u128 + 1) / 2 <= appended;
        // The smallest step that is long enough: double an upper bound until
        // it is long enough, then halve the gap. (`0` is always too short.)
        let (mut lo, mut hi) = (0, 1);
        while too_short(hi) {
            hi *= 2;
        }
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            if too_short(mid) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        hi
    }

    /// The number of letters grown so far.
    fn len(&self) -> usize {
        self.letters.len()
    }

    /// Follows the letter at `pos` (counted from 0) back through the copies
    /// to the seed: gives the place of the seed letter it is a copy of, and
    /// the step that appended each letter followed on the way. Step N
    /// appends the reverse of the letters at `N-1..2N-1`, so the letter `k`
    /// places into the appended block is a copy of the letter at `2N-2-k`,
    /// which is always an earlier letter of the string.
    fn follow(&self, mut pos: usize) -> (usize, Vec<usize>) {
        let mut steps = Vec::new();
        while pos >= self.seed.len() {
            let n = Self::step_of(self.seed.len(), pos);
            let k = pos - Self::len_after(self.seed.len(), n - 1);
            steps.push(n);
            pos = 2 * n - 2 - k;
        }
        (pos, steps)
    }

    /// The letter at `pos` (counted from 0), followed back to the seed
    /// without growing the string.
    fn letter_at(&self, pos: usize) -> char {
        let (seed_pos, _) = self.follow(pos);
        self.seed[seed_pos]
    }

    /// The letters at `positions`, each followed back to the seed without
    /// growing the string.
    fn letters_traced(&self, positions: &Places) -> String {
        positions.clone().map(|p| self.letter_at(p)).collect()
    }

    /// Performs the next step: the N letters starting at the Nth letter of
    /// the string, in reverse order, are appended.
    fn step(&mut self) {
        let n = self.steps + 1;
        let end = 2 * n - 1;
        assert!(self.letters.len() >= end, "the string is too short for step {n}");
        let copied: Vec<char> = self.letters[n - 1..end].iter().rev().copied().collect();
        self.letters.extend_from_slice(&copied);
        self.steps = n;
    }

    /// Grows the string until it holds at least `len` letters.
    fn extend_to(&mut self, len: usize) {
        while self.letters.len() < len {
            self.step();
        }
    }

    /// The letters at `positions`, growing the string only as far as needed
    /// to hold the last of them.
    fn letters_grown(&mut self, positions: &Places) -> String {
        self.extend_to(positions.end);
        self.letters[positions.clone()].iter().collect()
    }
}

/// The password read from the string grown from the seed, checked letter by
/// letter against copies followed back to the seed.
fn part_one(params: &Params) -> String {
    let positions = params.password_positions();
    let mut word = Word::new(&params.seed);
    let password = word.letters_grown(&positions);
    assert_eq!(word.len(), Word::len_after(params.seed.len(), word.steps));
    let followed = word.letters_traced(&positions);
    assert_eq!(followed, password, "the password letters do not trace back to the seed");
    password
}

/// The password of part 2, which lies [`OFFSET`] letters further along: far
/// too far to grow the string, so every letter is followed back to the seed.
fn part_two(params: &Params) -> String {
    let shifted = params.shifted();
    let word = Word::new(&shifted.seed);
    word.letters_traced(&shifted.password_positions())
}

fn main() {
    let params = Params::parse(&read_input("inputs/day-08a.txt"));
    let mut word = Word::new(&params.seed);
    let password = word.letters_grown(&params.password_positions());
    println!(
        "seed {} grown by {} steps to {} letters",
        params.seed, word.steps, word.len()
    );
    assert_eq!(password, part_one(&params));
    println!("part 1: {password}");

    let shifted = params.shifted();
    let positions = shifted.password_positions();
    let word = Word::new(&shifted.seed);
    let (seed_pos, steps) = word.follow(positions.start);
    println!(
        "part 2: the first password letter was appended by step {} and is a copy of seed letter {} after following {} copies",
        steps[0],
        seed_pos + 1,
        steps.len()
    );
    let password = part_two(&params);
    assert_eq!(word.letters_traced(&positions), password);
    println!("part 2: {password}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

    /// The string after each step of the worked example.
    const STEPS: [&str; 11] = [
        "abcdea",
        "abcdeacb",
        "abcdeacbedc",
        "abcdeacbedccaed",
        "abcdeacbedccaedebcae",
        "abcdeacbedccaedebcaecdebca",
        "abcdeacbedccaedebcaecdebcaaccdebc",
        "abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb",
        "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde",
        "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd",
        "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc",
    ];

    /// The step that appends the letter at place 100000000000054 (counted from
    /// 0) after the seed, and the places its block of letters occupies,
    /// worked out by hand: 14142136^2 = 200000010642496, so
    /// 14142135 * 14142136 / 2 = 99999998250180 and
    /// 14142136 * 14142137 / 2 = 100000012392316.
    const BIG_STEP: usize = 14_142_136;
    const BIG_BLOCK: Places = 99_999_998_250_180..100_000_012_392_316;

    /// The places of the `length` letters starting at `start`, counted from 1.
    fn places(start: usize, length: usize) -> Places {
        start - 1..start - 1 + length
    }

    #[test]
    fn example_parameters_parse() {
        let params = Params::parse(EXAMPLE);
        assert_eq!(params.seed, "abcde");
        assert_eq!((params.start, params.length), (60, 8));
        assert_eq!(params.password_positions(), 59..67);
        // Part 2 moves the password 100000000000000 letters further.
        assert_eq!(params.shifted().password_positions(), 100_000_000_000_059..100_000_000_000_067);
    }

    #[test]
    fn example_steps_match_the_diagram() {
        let mut word = Word::new("abcde");
        for (n, expected) in STEPS.iter().enumerate() {
            word.step();
            assert_eq!(word.letters, expected.chars().collect::<Vec<_>>(), "after step {}", n + 1);
            assert_eq!(word.len(), Word::len_after(5, n + 1));
        }
    }

    #[test]
    fn example_part_one_is_dceacbed() {
        assert_eq!(part_one(&Params::parse(EXAMPLE)), "dceacbed");
        // The password ends at the 67th letter, so step 10 (60 letters) is
        // not enough and step 11 is the first that holds it.
        let mut word = Word::new("abcde");
        word.extend_to(67);
        assert_eq!((word.steps, word.len()), (11, 71));
        assert_eq!(word.letters_grown(&places(60, 8)), "dceacbed");
    }

    #[test]
    fn example_part_two_is_edebcaac() {
        let params = Params::parse(EXAMPLE);
        assert_eq!(part_two(&params), "edebcaac");
        // The password ends at the 100000000000067th letter: growing the
        // string that far is out of the question, so it is only traced.
        let shifted = params.shifted();
        assert_eq!(shifted.start + shifted.length - 1, 100_000_000_000_067);
    }

    #[test]
    fn step_of_finds_the_blocks() {
        // Agrees with counting the steps one by one, with and without a seed.
        for seed_len in [0, 5, 8] {
            for appended in 0..5000 {
                let mut n = 1;
                while Word::len_after(0, n) <= appended {
                    n += 1;
                }
                assert_eq!(Word::step_of(seed_len, seed_len + appended), n, "{seed_len} + {appended}");
            }
        }
        // The hand-worked boundaries of the block that holds the part 2
        // passwords: its first letter is the 99999998250180th after the seed.
        assert_eq!(BIG_BLOCK.start, Word::len_after(0, BIG_STEP - 1));
        assert_eq!(BIG_BLOCK.end, Word::len_after(0, BIG_STEP));
        assert_eq!(Word::step_of(0, BIG_BLOCK.start - 1), BIG_STEP - 1);
        assert_eq!(Word::step_of(0, BIG_BLOCK.start), BIG_STEP);
        assert_eq!(Word::step_of(0, BIG_BLOCK.end - 1), BIG_STEP);
        assert_eq!(Word::step_of(8, 8 + BIG_BLOCK.start), BIG_STEP);
    }

    #[test]
    fn example_part_two_password_lies_in_one_block() {
        // All 8 letters starting at the 100000000000060th lie in the block
        // appended by step 14142136, and are copies of earlier letters.
        let shifted = Params::parse(EXAMPLE).shifted();
        let positions = shifted.password_positions();
        assert_eq!(positions, 100_000_000_000_059..100_000_000_000_067);
        let word = Word::new(&shifted.seed);
        for p in positions.clone() {
            assert!(BIG_BLOCK.contains(&(p - 5)), "{p}");
            let (seed_pos, steps) = word.follow(p);
            assert_eq!(steps[0], BIG_STEP, "{p}");
            assert!(steps.windows(2).all(|w| w[1] < w[0]), "{p}: {steps:?}");
            assert!(seed_pos < 5, "{p}");
        }
        assert_eq!(word.letters_traced(&positions), "edebcaac");
    }

    #[test]
    fn every_letter_traces_back_to_the_seed() {
        // Following the copies backwards gives every letter of a grown
        // string, for seeds of several lengths.
        for seed in ["ab", "abc", "abcde", "abcdefgh"] {
            let mut word = Word::new(seed);
            word.extend_to(100_000);
            let traced = word.letters_traced(&(0..word.len()));
            assert_eq!(traced, word.letters.iter().collect::<String>(), "seed {seed}");
            // Every letter beyond the seed belongs to some step, and the
            // last letter was appended by the last step.
            let last = (word.seed.len()..word.len()).map(|p| Word::step_of(seed.len(), p)).max();
            assert_eq!(last, Some(word.steps), "seed {seed}");
            // Each copy is of an earlier letter, so the way back is finite.
            for p in word.seed.len()..word.len() {
                let (_, steps) = word.follow(p);
                assert!(steps.windows(2).all(|w| w[1] < w[0]), "{seed}: {p}: {steps:?}");
            }
        }
    }

    #[test]
    fn the_string_is_only_read_never_rewritten() {
        // Growing further leaves the earlier letters as they were.
        let mut word = Word::new("abcde");
        word.extend_to(30);
        let short = word.letters.clone();
        word.extend_to(500);
        assert_eq!(&word.letters[..short.len()], &short[..]);
    }

    #[test]
    fn a_single_letter_cannot_be_extended_but_two_always_can() {
        // Step 1 turns "a" into "aa", but step 2 needs the two letters from
        // the second one and there is only one: a seed of a single letter
        // cannot be extended, which is refused up front.
        assert_eq!(Word::len_after(1, 1), 2);
        assert!(Word::len_after(1, 1) < 2 * 2 - 1);
        assert!(std::panic::catch_unwind(|| Word::new("a")).is_err());
        // Two letters are always enough: before every step N the string holds
        // at least the 2N - 1 letters that the step reads, so every appended
        // letter is a copy of a letter that exists.
        for n in 1..10_000 {
            assert!(Word::len_after(2, n - 1) >= 2 * n - 1, "step {n}");
        }
    }

    #[test]
    fn real_input_part_one_traces_back_to_the_seed() {
        let params = Params::parse(&read_input("inputs/day-08a.txt"));
        assert_eq!((params.start, params.length), (1589, 16));
        let mut word = Word::new(&params.seed);
        let password = word.letters_grown(&params.password_positions());
        // 8 letters from the seed and 1596 from 56 steps make 1604, exactly
        // enough for a password ending at the 1604th letter.
        assert_eq!((word.steps, word.len()), (56, 1604));
        assert_eq!(password, part_one(&params));
        assert_eq!(word.letters_traced(&params.password_positions()), password);
    }

    #[test]
    fn real_input_part_two_password_lies_in_one_block() {
        let params = Params::parse(&read_input("inputs/day-08a.txt"));
        let shifted = params.shifted();
        assert_eq!((shifted.start, shifted.length), (100_000_000_001_589, 16));
        let word = Word::new(&shifted.seed);
        // All 16 letters lie in the block that step 14142136 appends to the
        // string grown from the 8-letter seed.
        let block = 8 + BIG_BLOCK.start..8 + BIG_BLOCK.end;
        assert!(shifted.password_positions().all(|p| block.contains(&p)), "{block:?}");
        for p in shifted.password_positions() {
            let (seed_pos, steps) = word.follow(p);
            assert_eq!(steps[0], BIG_STEP, "{p}");
            assert!(steps.windows(2).all(|w| w[1] < w[0]), "{p}: {steps:?}");
            assert!(seed_pos < 8, "{p}");
        }
        let password = part_two(&params);
        assert_eq!(password.len(), 16);
        assert_eq!(password, word.letters_traced(&shifted.password_positions()));
        assert!(password.chars().all(|c| shifted.seed.contains(c)));
    }
}
