# Day 2: Fulminating Farmland

Accepted answers (from the site): part 1 `3769`, part 2 `6175`.

Part 1 sums the robot's forward distance through a repeating six-colour cycle
(`roygbv`) to each instructed colour, a same-colour move costing a full lap of
6. Part 2 asks for the longest total distance over any reordering of the
program.

## How this day was run

From Day 2 on, the models run as **subagents** of the top-level Claude Code
session (Agent tool with a model override), all four in parallel with an
identical prompt apart from the workspace path. When all four agreed on part 1,
it was submitted automatically, which unlocked part 2; part 2 was then sent to
each subagent as a follow-up message, so each model's day is one continuous
conversation.

Subagents don't load the workspace's `CLAUDE.md` or `.claude/settings.json`,
so the prompt told each to read and follow its `CLAUDE.md`, and the
transcripts were audited afterwards. Subagents also run with a different
system prompt and a 5-minute prompt cache (standalone sessions use 1-hour
cache writes), so **these costs are comparable with each other but not with
Day 1's standalone runs**.

## Results

All four models solved both parts on the first attempt and agreed on both
answers. Each committed solution rebuilds, passes its example tests, and
reproduces both answers.

| Model | Part 1 | Part 2 | Active time | Requests | Tool calls | Output tokens | Cost | Rules |
|-------|:------:|:------:|------------:|---------:|-----------:|--------------:|-----:|-------|
| Haiku 5.5  | ✅ | ✅ | 35s | 11 | 10 | 6,059 | **$0.013** | followed |
| Sonnet 5.5 | ✅ | ✅ | 28s |  7 |  7 | 2,155 | **$0.147** | followed |
| Opus 5.5   | ✅ | ✅ | 47s |  9 |  8 | 3,692 | **$0.356** | followed |
| Fable 5.2  | ✅ | ✅ | 25s |  6 |  6 | 2,550 | **$0.555** | followed |

Tool calls exclude the two hand-back calls each subagent makes to report.
Active time is the sum of both turns, excluding the wait while part 1 was
submitted (about 3 minutes, inside the 5-minute cache lifetime, so the
follow-up reused the cache).

## Rule compliance

No violations. No model used the web, ran git, or touched anything outside its
own workspace. Sonnet, Opus and Fable again used a short `python3` script in
part 2, but only to splice new Rust code into `src/bin/day02.rs` before
running cargo; the solutions are pure Rust.

## Approaches

- **Part 1:** all four track only the position within the six-colour cycle
  and add `((target - pos - 1) mod 6) + 1` per instruction.
- **Part 2:** all four arrived at the same greedy algorithm: count the
  instructions of each colour, then at every step use the remaining colour
  that moves the robot furthest. Haiku, Opus and Fable noted that the six
  distances from any position are distinct (1 to 6), so the greedy choice is
  never ambiguous. None of them gave a proof that greedy is optimal; the
  examples and the accepted answer support it.
- Opus additionally checked the puzzle's two rearranged example programs
  through its part 1 code.

## Details

Per-session token tables and full tool-call lists are in
`day-02-<model>-transcripts.md`. Subagent transcripts have no `cost-state`
record, so cost is computed from per-message usage at the published rates;
any side requests Claude Code makes outside the transcript are not counted.
Generated
with `python3 -I tools/transcript_report.py MODEL PATH.jsonl`.
