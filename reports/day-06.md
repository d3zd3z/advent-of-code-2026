# Day 6: Obscured Airfield

Accepted answers (from the site): part 1 `1142`, part 2 `35,57`.

The input lists the wires between runway lights, which form an n×n grid
(41×41 here) whose layout is not given. Part 1 asks for the ID of the centre
light. Part 2 asks for the grid coordinates of light 2026 once the grid is
rebuilt and oriented so that lights 1, 2 and 3 sit at given coordinates.

Run as on Days 2-5: four parallel subagents, part 1 auto-submitted on
agreement, part 2 as a follow-up message.

## Results

All four models solved both parts on the first attempt and agreed on both
answers. Each committed solution rebuilds, passes its example tests, and
reproduces both answers.

| Model | Part 1 | Part 2 | Active time | Requests | Tool calls | Output tokens | Cost | Rules |
|-------|:------:|:------:|------------:|---------:|-----------:|--------------:|-----:|-------|
| Haiku 5.5  | ✅ | ✅ | 2m17s | 12 | 10 | 29,239 | **$0.029** | minor: scratch copy in `/tmp` |
| Sonnet 5.5 | ✅ | ✅ |   41s |  7 |  7 |  4,066 | **$0.137** | followed |
| Opus 5.5   | ✅ | ✅ | 1m11s | 10 |  9 |  6,373 | **$0.363** | followed |
| Fable 5.2  | ✅ | ✅ |   46s |  6 |  6 |  4,999 | **$0.539** | followed |

Tool calls exclude the two hand-back calls; active time is from transcript
timestamps. This was the hardest day so far, especially for Haiku: its part 2
took several attempts and about 29K output tokens, roughly five times the
others, though it still cost only $0.03.

## Rule compliance

- **Haiku 5.5:** while debugging part 2 it ran
  `cp src/bin/day06.rs /tmp/unused` to keep a backup of its own source before
  inserting debug output, then removed the copy with `rm -f /tmp/unused` when
  done, and said so in its report unprompted. Nothing was read from outside the
  workspace and no information was gained, but writing to `/tmp` breaks the
  "only your workspace" rule. The audit tool previously only checked file-tool
  paths; it now also flags absolute paths in shell commands, and re-running it
  over every earlier transcript found no other cases.
- **Sonnet, Opus, Fable:** no violations.
- All `python3` calls (Haiku 4, others 1 each) were text edits of
  `src/bin/day06.rs` or `answers.md`, with no computation.

## Approaches

- **Part 1:** four different methods, all giving the same light:
  - Sonnet and Fable: BFS from every light, centre = unique minimum
    eccentricity. Fable also asserted the light count is an odd square, the
    radius is side−1, and there are exactly four corners.
  - Opus: corners are the four lights with two wires; the centre is the one
    light exactly n−1 steps from all four corners (BFS from 4 nodes only).
  - Haiku: repeatedly peel off boundary lights (fewer than 4 remaining
    neighbours) until one is left.
- **Part 2:** Sonnet, Opus and Fable all rebuilt coordinates from BFS
  distances to two adjacent corners, then tried the 8 rotations/reflections
  and kept the one placing lights 1-3 correctly. Opus also allowed for a
  uniform scale (it turned out to be 1) and checked every wire is a unit step;
  Fable checked every light lands on a distinct cell. Haiku instead grew the
  embedding outward from a corner square, which stalled twice on ambiguous
  placements before it switched to extending across 4-cycles with a
  single-light fallback; it then validated the full embedding.

## Details

Per-session token tables and tool-call lists: `day-06-<model>-transcripts.md`.
