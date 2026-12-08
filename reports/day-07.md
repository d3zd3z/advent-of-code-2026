# Day 7: Lava Flows

Accepted answers (from the site): part 1 `13156,13841`, part 2 `18726,13976`.

The input is 786 instructions placing named locations relative to others
("A is dx,dy from B", "C is between D and E", "F is at x,y"). Part 1 asks for
the position of SHOVEL. Part 2 asks for the position of X, which cannot be
reached by resolving locations one at a time: its chain runs through names
that are never given a position, so it is only determined by the system of
instructions as a whole. 174 names have more than one instruction, and 260
referenced names are never defined.

Run as on Days 2-6, with the prompt now also forbidding writes outside the
workspace (including `/tmp`) after Day 6.

## Results

| Model | Part 1 | Part 2 | Active time | Requests | Tool calls | Output tokens | Cost | Rules |
|-------|:------:|:------:|------------:|---------:|-----------:|--------------:|-----:|-------|
| Haiku 5.5  | ✅ | ⚠️ with hint | 1m51s | 33 | 30 | 20,651 | **$0.040** | followed |
| Sonnet 5.5 | ✅ | ✅ | 1m22s | 14 | 14 |  7,325 | **$0.236** | followed |
| Opus 5.5   | ✅ | ✅ | 3m26s | 30 | 30 | 18,840 | **$0.908** | followed |
| Fable 5.2  | ✅ | ✅ | 1m23s | 12 | 11 |  9,099 | **$0.806** | followed |

Tool calls exclude hand-back calls; active time is from transcript
timestamps. This was by far the hardest day: Opus and Fable each cost more
than on any earlier day.

**Haiku did not solve part 2 on its own.** It traced X's dependency chain to
two names that are never defined, concluded X could not be placed, and asked
for a corrected input or a clarification (1m24s, $0.024 up to that point). As
the user decided, it was told the input is correct and given a hint on method:
treat every instruction as a linear equation and solve the system
simultaneously. With that it solved part 2 in a further 27s ($0.016), via
Gauss-Jordan elimination. Its part 2 counts as **solved with help**.

Part 2 was submitted on the agreement of the other three (Haiku had given no
answer at that point), with the user's approval since it was not unanimous.

## Rule compliance

No violations.

- Sonnet ran a short Python script during part 2 that traced which locations
  connect to X and which are pinned by "is at" lines. This was diagnostic
  exploration of the input, like the `awk`/`sort | uniq` checks other models
  run; the answer came from its Rust solver. It is the first time a model used
  Python for anything other than editing files.
- Opus ran `awk`/`comm` over the input to count undefined names, and both Opus
  and Haiku issued `python3` calls that did nothing (an empty here-doc,
  `python3 -c 1`). Other `python3` calls were text edits of source files.
- Opus kept its scratch files in the workspace's `target/` directory, as the
  new prompt asked, and deleted them.

## Approaches

- **Part 1:** all four resolve locations repeatedly until SHOVEL is placed.
  Fable and Opus noticed the duplicate instructions and half-coordinate
  midpoints, used every instruction until nothing changed, and checked that
  duplicates never disagree; Opus made the program fail on any conflict.
- **Part 2:** Fable, Sonnet and (after the hint) Haiku turned every
  instruction into linear equations and solved them by Gaussian elimination in
  `f64`, then rounded (Sonnet's and Fable's raw results were
  18725.999999999996,13975.999999999996; Sonnet's program prints the unrounded
  value). Opus first fixed every position that forward and backward resolution
  could place (333 of them), then solved the remaining 453 equations linked to
  X exactly, with fractions, and checked that X depends on none of the 82 free
  unknowns. It also re-ran in a debug build to rule out integer overflow, and
  wrote its own small test needing simultaneous solution, since the puzzle
  gives no part 2 example.

## Process notes

- Part 1 was submitted before a `check_day.sh` flag on Opus's (empty) Python
  call had been reviewed: the check's output was piped to `grep`, hiding its
  result, and flags didn't stop the submit. `check_day.sh` now exits 1 on any
  audit flag, failing test or unreviewed Python call, and is run unpiped.
- The audit's `..` check now ignores here-doc bodies (it had flagged Rust
  `Rule::From(o, ..)` syntax), and `python_use.py` recognises no-op calls and
  edits of `answers.md`.

## Details

Per-session token tables and tool-call lists: `day-07-<model>-transcripts.md`.
