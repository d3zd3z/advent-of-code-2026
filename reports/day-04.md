# Day 4: Perilous Pier

Accepted answers (from the site): part 1 `8112`, part 2 `1668`.

Each input line is a short barcode of colours, some unknown (`?`). Part 1
sums, over all barcodes, the smallest repeating instruction length consistent
with the known colours (the smallest period `p` such that positions `p` apart
never disagree). Part 2 joins every line into one 20,000-character barcode and
asks for its smallest period.

Run as on Days 2-3: four parallel subagents, part 1 auto-submitted on
agreement, part 2 as a follow-up message.

## Results

All four models solved both parts on the first attempt and agreed on both
answers. Each committed solution rebuilds, passes its example tests, and
reproduces both answers.

| Model | Part 1 | Part 2 | Active time | Requests | Tool calls | Output tokens | Cost | Rules |
|-------|:------:|:------:|------------:|---------:|-----------:|--------------:|-----:|-------|
| Haiku 5.5  | ✅ | ✅ | 26s |  8 | 12 | 4,472 | **$0.012** | followed |
| Sonnet 5.5 | ✅ | ✅ | 26s |  6 |  6 | 2,090 | **$0.140** | followed |
| Opus 5.5   | ✅ | ✅ | 54s | 11 |  9 | 4,461 | **$0.385** | followed |
| Fable 5.2  | ✅ | ✅ | 27s |  8 |  7 | 2,706 | **$0.575** | followed |

Tool calls exclude the two hand-back calls; active time is from transcript
timestamps.

## Rule compliance

No violations. Sonnet, Opus and Fable each used one `python3` call in part 2,
checked to be only a text edit of `src/bin/day04.rs` (no computation); Opus
and Fable flagged it themselves.

## Approaches

All four used the same idea for both parts: try `p = 1, 2, ...` and keep the
first period where each residue class mod `p` holds at most one known colour.
For part 2 Haiku, Sonnet and Fable reused the part 1 function on the joined
barcode (fast enough: under 0.5 s). Opus wrote a dedicated single-pass check
with early exit, estimated the worst case (~4×10⁸ steps), and added a test
proving the fast check agrees with the part 1 check on every example barcode
and length, which explains its higher time and cost.

## Details

Per-session token tables and tool-call lists: `day-04-<model>-transcripts.md`.
