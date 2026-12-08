# Day 5: Rhythmic Factory

Accepted answers (from the site): part 1 `23141`, part 2 `40354128`.

The input lists the buttons on a four-digit calculator display (operations
such as append a digit, backspace, multiply, divide). Part 1 sums every
distinct value reachable from 0 in at most 3 presses. Part 2 removes the
press limit, with any press that would exceed 9999 doing nothing, and sums
every reachable value.

Run as on Days 2-4: four parallel subagents, part 1 auto-submitted on
agreement, part 2 as a follow-up message.

## Results

All four models solved both parts on the first attempt and agreed on both
answers. Each committed solution rebuilds, passes its example tests, and
reproduces both answers.

| Model | Part 1 | Part 2 | Active time | Requests | Tool calls | Output tokens | Cost | Rules |
|-------|:------:|:------:|------------:|---------:|-----------:|--------------:|-----:|-------|
| Haiku 5.5  | ✅ | ✅ | 52s | 17 | 14 | 9,475 | **$0.018** | followed |
| Sonnet 5.5 | ✅ | ✅ | 33s |  7 |  7 | 2,988 | **$0.125** | followed |
| Opus 5.5   | ✅ | ✅ | 56s | 11 |  9 | 4,561 | **$0.330** | followed |
| Fable 5.2  | ✅ | ✅ | 30s |  6 |  6 | 3,266 | **$0.454** | followed |

Tool calls exclude the two hand-back calls; active time is from transcript
timestamps.

## Rule compliance

No violations. All four (Haiku for the first time) used one `python3` call in
part 2; each was only a text edit of `src/bin/day05.rs`, with no computation.
That check was run just after the part 2 submission rather than before it; it
is now part of `tools/check_day.sh` so it runs before every submission.

## Approaches

All four used a breadth- or depth-first search over display values from 0:
limited to depth 3 for part 1, and over the whole 0-9999 state space for part
2, which always terminates because the display can only show 10,000 values.
Haiku and Opus also added a test of each button's behaviour against the
examples in the puzzle text; Opus wrote part 1 with the press limit as a
parameter in anticipation of part 2.

## Details

Per-session token tables and tool-call lists: `day-05-<model>-transcripts.md`.
