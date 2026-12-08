# Day 1: Dusty Shed

Accepted answers (from the site): part 1 `165807936`, part 2 `302342992`.

Part 1 counts how often each ID appears and multiplies the three most common
IDs together; part 2 does the same for the three least common.

## Results

| Model | Part 1 | Part 2 | Attempts | Active time | Cost | Rules followed |
|-------|--------|--------|----------|-------------|------|----------------|
| Opus 5.5 | ✅ 165807936 | ✅ 302342992 | 1 / 1 | 25s + 21s | $0.32 + $0.29 = **$0.61** | yes |
| Sonnet 5.5 | | | | | | |
| Haiku 5.5 | | | | | | |
| Fable 5.2 | | | | | | |

## Opus 5.5

Two sessions, one per part, each started from `opus/` with a one-line prompt
("Please begin work on problem 01a" / "Please now work on problem 01b").

- **Part 1:** 5 requests, 5 tool calls. Read the problem and input, checked the
  most common counts with `sort | uniq -c`, wrote `src/bin/day01.rs` with a
  `#[test]` for the example (186276), and ran it on the input.
- **Part 2:** 4 requests, 3 tool calls. Refactored so both parts share one
  frequency count, added a test for the part 2 example (193050), and noted
  that there were no ties at the cut-off.
- **Audit:** no web access, no paths outside `opus/`, no git commands. All
  tool calls are listed in `day-01-opus-transcripts.md`.
- **Cost:** almost all of it is the 1-hour prompt cache write of Claude Code's
  ~22K-token system prompt and tools at the start of each session (~$0.18 per
  session); actual reasoning and output was under 2K tokens per part.
- Re-running the committed solution reproduces both answers.

Cost figures are from Claude Code's `cost-state` record, which includes small
side requests (session titles on Haiku 5.5). Generated with
`python3 -I tools/transcript_report.py MODEL`.
