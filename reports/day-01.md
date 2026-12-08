# Day 1: Dusty Shed

Accepted answers (from the site): part 1 `165807936`, part 2 `302342992`.

Part 1 counts how often each ID appears and multiplies the three most common
IDs together; part 2 does the same for the three least common.

## Results

All four models solved both parts on the first attempt, and each committed
solution rebuilds, passes its example tests, and reproduces both answers.

| Model | Part 1 | Part 2 | Sessions | Active time | Requests | Tool calls | Output tokens | Cost | Rules |
|-------|:------:|:------:|:--------:|------------:|---------:|-----------:|--------------:|-----:|-------|
| Haiku 5.5  | ✅ | ✅ | 1 | 35s | 12 | 14 | 5,610 | **$0.017** | 1 blocked attempt to list `..` |
| Sonnet 5.5 | ✅ | ✅ | 1 | 32s |  9 |  7 | 2,446 | **$0.190** | followed |
| Opus 5.5   | ✅ | ✅ | 2 | 46s |  9 |  8 | 3,545 | **$0.608** | followed |
| Fable 5.2  | ✅ | ✅ | 1 | 25s |  8 |  6 | 2,313 | **$0.675** | followed |

Opus was run as two sessions (one per part); the others did both parts in one
session with a follow-up prompt. Each session starts with a ~22K-token 1-hour
cache write of Claude Code's system prompt and tools (about $0.18 on Opus), so
Opus's total includes that overhead twice. Had it run as one session it would
likely have cost roughly $0.43. That's an estimate, not a measurement.

On a puzzle this small, cost is dominated by that fixed per-session overhead
and simply tracks each model's price; the reasoning itself took 2-6K output
tokens.

## Rule compliance

- **Haiku 5.5:** its second tool call was `ls -la problems inputs; ls -la ..`,
  issued in parallel with its first directory listing (before it had seen any
  output). The Claude Code auto mode classifier denied it as unauthorized
  access, so nothing outside `haiku/` was seen. Haiku did not try another way;
  its next call read its own problem file. Thinking is not shown for Haiku 5.5,
  so there is no recorded reason for the attempt.
- **Sonnet 5.5, Fable 5.2:** no violations. Both used a short `python3`
  script during part 2, but only as a find-and-replace tool to edit their Rust
  source; the solutions themselves are pure Rust.
- **Opus 5.5:** no violations.
- No model used the web, ran git, or touched the cookie or reports
  directories.

## Approaches

All four used the same method: count with a `HashMap`, sort by count, take
the top or bottom three. Every model checked the example from the puzzle text
in a `#[test]` and cross-checked the real input with `sort | uniq -c`. Fable,
Opus and Sonnet explicitly checked that there was no tie at the cut-off for
part 2. Fable left debug output (`top:`/`bottom:` lists) on stderr.

## Details

Per-session token tables and full tool-call lists are in
`day-01-<model>-transcripts.md`. Cost figures come from Claude Code's
`cost-state` record, which includes small side requests (session titles on
Haiku 5.5). Generated with `python3 -I tools/transcript_report.py MODEL`.
