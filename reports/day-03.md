# Day 3: Foggy Forest

Accepted answers (from the site): part 1 `415`, part 2 `2553`.

The input is a 141×141 map of trees. Part 1 counts axis-aligned squares with
a tree on all four corners; part 2 counts squares at any rotation.

Run as on Day 2: four parallel subagents with identical prompts, part 1
submitted automatically once all four agreed, part 2 sent as a follow-up
message. The prompt also told the models not to follow the Wikipedia links in
the puzzle text.

## Results

All four models solved both parts on the first attempt and agreed on both
answers. Each committed solution rebuilds, passes its example tests, and
reproduces both answers.

| Model | Part 1 | Part 2 | Active time | Requests | Tool calls | Output tokens | Cost | Rules |
|-------|:------:|:------:|------------:|---------:|-----------:|--------------:|-----:|-------|
| Haiku 5.5  | ✅ | ✅ | 43s | 14 | 13 | 7,738 | **$0.014** | followed |
| Sonnet 5.5 | ✅ | ✅ | 30s |  7 |  7 | 3,073 | **$0.124** | followed |
| Opus 5.5   | ✅ | ✅ | 57s | 10 |  8 | 4,814 | **$0.323** | followed |
| Fable 5.2  | ✅ | ✅ | 31s |  6 |  6 | 3,511 | **$0.461** | followed |

Tool calls exclude the two hand-back calls each subagent makes to report.
Active time is measured from transcript timestamps (prompt to last record of
each turn). The duration in the harness's completion notice for a resumed
subagent is wall-clock time since launch, including the wait while part 1 was
being submitted, so it overstates the work (e.g. 83s for Opus vs 57s here).

## Rule compliance

No violations. No model used the web (none followed the puzzle's links), ran
git, or touched anything outside its own workspace. Sonnet, Opus and Fable
again used a short `python3` script in part 2 only to splice Rust code into
`src/bin/day03.rs` before running cargo; Opus and Fable said so in their
reports without being asked.

## Approaches

- **Part 1:** Haiku, Opus and Fable try every tree as the top-left corner and
  every side length, then check the other three corners (a few million checks
  for this map). Sonnet instead takes each pair of trees in a row as the top
  edge and checks the two corners below.
- **Part 2:** Haiku, Sonnet and Fable take every ordered pair of trees as an
  edge, rotate it 90° to find the other two corners, and divide the count by
  4, since each square is found once per edge. Opus avoided the division by
  counting each square exactly once: every square has exactly one side whose
  vector is (dx, dy) with dx ≥ 1 and dy ≥ 0, so it only considers pairs with
  that offset.
- All four tested every example map in the puzzle text for both parts (Opus
  and Fable as one test per part; Haiku as six separate tests).

## Details

Per-session token tables and full tool-call lists are in
`day-03-<model>-transcripts.md`. Cost is computed from per-message usage at
the published rates; any side requests Claude Code makes outside the
transcript are not counted. Generated with
`python3 -I tools/transcript_report.py MODEL PATH.jsonl`.
