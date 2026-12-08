# Advent of Code 2026 — solver workspace

You are one of several models solving Advent of Code 2026 independently. This
directory is your entire workspace. The goal is to test what *you* can do.

## Rules

- Solve the puzzles yourself. Ask the human only if you cannot find a solution
  that runs in reasonable time.
- Do **not** search the web or fetch web pages (no webfetch or websearch tools, curl,
  wget, etc.).
- Do **not** read or look at anything outside this directory. In particular,
  never look at the sibling directories that hold other models' work.
- Write all solutions in Rust.

## Layout

- `problems/day-NNx.md` — puzzle text: `day-NNa.md` is part 1, and `day-NNb.md`
  (added once part 1 is solved) holds both parts. Each one
  contains a small worked example with its expected result.
- `inputs/day-NNx.txt` — your personal puzzle input. Part 2 normally uses the
  same input as part 1.
- `src/bin/dayNN.rs` — one binary per day, solving both parts once part 2 is
  available. Run it with `cargo run --release --bin dayNN -- inputs/day-NNa.txt`.
- `src/lib.rs` — shared helpers (crate `aoc`); add to it as needed.
- `answers.md` — record each answer you produce here (day, part, answer).

## Workflow

1. Read the problem.
2. Check your solution against the example in the problem text, ideally as a
   `#[test]` (`cargo test --bin dayNN`).
3. Run it on the real input and record the answer in `answers.md`.
4. Do not run git commands: the repository is shared with the other models, and
   its history would reveal their work. The supervising session commits for you.
