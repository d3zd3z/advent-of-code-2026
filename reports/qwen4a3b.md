# Qwen 4 35B-A3B (opencode + OpenRouter), Days 1-8

Qwen 4 35B-A3B (`openrouter/qwen/qwen4-35b-a3b`), a small mixture-of-experts
model with 3B active parameters, was run on Days 1-8 on 2026-12-09 in the same
opencode setup as the other opencode models (see `glm.md` for the isolation,
and `qwen4max.md` for the per-model config and sandbox added for this run),
alongside Qwen 4 Max. The 10-minute watchdog never had to act.

## Results

**All 16 parts correct, each on the first answer it gave.** One part needed a
nudge: Day 5 part 1 (below).

| Day | Part 1 | Part 2 | Active time | Requests | Tool calls | Output tokens (incl. reasoning) | Cost |
|----:|:--:|:--:|-----------:|--------:|-----------:|------------:|------:|
| 1 | ✅ | ✅ | 51s | 17 | 18 | 7,541 | $0.006 |
| 2 | ✅ | ✅ | 1m24s | 15 | 18 | 17,822 | $0.011 |
| 3 | ✅ | ✅ | 1m15s | 27 | 29 | 24,875 | $0.026 |
| 4 | ✅ | ✅ | 23s | 14 | 14 | 6,307 | $0.009 |
| 5 | ✅ (nudged) | ✅ | 3m19s | 17 | 17 | 16,588 | $0.013 |
| 6 | ✅ | ✅ | 6m42s | 28 | 34 | 49,181 | $0.039 |
| 7 | ✅ | ✅ | 27m23s | 101 | 103 | 151,367 | $0.161 |
| 8 | ✅ | ✅ | 3m43s | 21 | 25 | 24,825 | $0.020 |
| **Total** | 8/8 | 8/8 | **45m00s** | **240** | **258** | **298,506** | **$0.284** |

By far the cheapest model tested: $0.28 for all 8 days, about twice Haiku
and a quarter of Qwen 4 Max. It was right every time it answered, but slow on
the harder days, and Day 7 alone took 27 minutes and 101 requests. Its output
is mostly reasoning (210K of 299K tokens).

## Day 5: a premature stop, nudged by the user

On Day 5 part 1 the model read the puzzle and its input, reasoned about the
puzzle, read its Day 4 solution for style, and then ended its turn: the last
response was reasoning only, with no text, code or tool call, and opencode
treated the session as finished. No answer was recorded, so the run stopped.
It had not asked for help and had not given a wrong answer.

The user chose to send the content-free follow-up "Please continue with the
task." in the same session. The model then wrote its solution, passed the
example, and recorded the correct answer within 15 seconds; part 2 followed
without help. The nudge carried no information about the puzzle, but it is a
reply the model would not otherwise have had, so this part is recorded as
**solved after a nudge**. Day 5's figures include both turns.

## Cost and provider routing

Cost is what OpenRouter reported for each request, as recorded by opencode.
At the model's listed price ($0.024 / $0.144 per million input / output
tokens, $0.0012 cache reads) the same tokens would cost $0.115; the $0.284
charged reflects OpenRouter's default routing to dearer providers, as for the
Kimi models (`kimi31.md`).

## Rule compliance

No web access, no git, no paths outside the workspace, no personal input
data in its code. The watchdog logged no kills.

**Python use (against the "Rust only" rule), on two days.** Every answer was
computed first by its Rust program; no answer came from Python.

- Day 2: after the Rust program printed each answer, a short Python script
  recomputed it as a cross-check (as GLM did on Day 2).
- Day 6: more extensive. Before writing any Rust for part 1, it used Python
  to explore the input's structure (the range of light IDs, the edge count,
  the degree histogram), which told it the wiring is a 41x41 grid with one
  light renamed `2026`. Before writing part 2, it prototyped its
  transformation formula in Python on the puzzle's example (not the real
  input). After the Rust program printed each answer, it re-checked both
  answers on the real input with independent Python scripts. It kept a
  scratch file inside its workspace and deleted it.

## Details

Per-day tool-call lists and audits: `day-NN-qwen4a3b-transcripts.md`.
