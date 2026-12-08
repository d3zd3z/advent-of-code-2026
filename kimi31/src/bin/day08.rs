use aoc::read_input;

const PART_TWO_OFFSET: u64 = 100_000_000_000_000;

fn length_after(seed_len: u64, step: u64) -> u64 {
    seed_len + step * (step + 1) / 2
}

fn containing_step(seed_len: u64, position: u64) -> u64 {
    let mut low = 1;
    let mut high = 1;
    while length_after(seed_len, high) < position {
        high *= 2;
    }

    while low < high {
        let mid = low + (high - low) / 2;
        if length_after(seed_len, mid) < position {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    low
}

fn letter_at(seed: &[u8], position: u64) -> u8 {
    let seed_len = seed.len() as u64;
    assert!(position > 0, "string positions are one-based");
    if position <= seed_len {
        return seed[position as usize - 1];
    }

    let step = containing_step(seed_len, position);
    let previous_len = seed_len + step * (step - 1) / 2;
    assert!(previous_len >= 2 * step - 1, "step extends past the string");

    // The appended letter at offset j came from source position 2 * step - j.
    let source_position = previous_len + 2 * step - position;
    letter_at(seed, source_position)
}

fn password(input: &str, start_offset: u64) -> String {
    let mut lines = input.lines();
    let seed = lines
        .next()
        .and_then(|line| line.strip_prefix("Seed: "))
        .expect("missing seed");
    let start: u64 = lines
        .next()
        .and_then(|line| line.strip_prefix("Password start: "))
        .expect("missing password start")
        .parse()
        .expect("invalid password start");
    let length: u64 = lines
        .next()
        .and_then(|line| line.strip_prefix("Password length: "))
        .expect("missing password length")
        .parse()
        .expect("invalid password length");

    let start = start + start_offset;
    let letters = (0..length)
        .map(|offset| letter_at(seed.as_bytes(), start + offset))
        .collect();
    String::from_utf8(letters).expect("password is not valid UTF-8")
}

fn main() {
    let input = read_input("inputs/day-08a.txt");
    println!("Part 1: {}", password(&input, 0));
    println!("Part 2: {}", password(&input, PART_TWO_OFFSET));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn part_one_example() {
        assert_eq!(password(EXAMPLE, 0), "dceacbed");
    }

    #[test]
    fn part_two_example() {
        assert_eq!(password(EXAMPLE, PART_TWO_OFFSET), "edebcaac");
    }
}
