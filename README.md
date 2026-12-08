# Advent of Code 2026 — model comparison

Each model solves the puzzles independently, in Rust, inside its own directory:

| Directory | Model  |
|-----------|--------|
| `haiku/`  | Haiku  |
| `sonnet/` | Sonnet |
| `opus/`   | Opus   |
| `fable/`  | Fable  |

Each model directory is a standalone Cargo package (`src/bin/dayNN.rs` per day,
shared helpers in `src/lib.rs`), with its own `CLAUDE.md` giving the rules and a
`.claude/settings.json` that denies web access and reads of the sibling
directories.

## Top-level layout

- `problems/day-NNx.md` — master copy of each puzzle text (`a` = part 1, `b` = part 2).
- `inputs/day-NNx.txt` — master copy of the personal puzzle input.
- `tools/distribute.sh day-NNx` — copy a puzzle and its input into every model dir.
- `reports/` — transcript audits, results and cost data (not visible to the models).

## Adding a day

1. Fetch the puzzle text into `problems/day-NNa.md`. Part 2 needs a logged-in
   session, so it has to be supplied by hand.
2. Save the input as `inputs/day-NNa.txt` (or `day-NNa.txt` at the top level).
3. Run `tools/distribute.sh day-NNa`.
4. Run each model from inside its own directory, e.g. `cd opus && claude --model opus`.
