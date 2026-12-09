# Qwen 4 Max (opencode + OpenRouter), Days 1-8

Qwen 4 Max (`openrouter/qwen/qwen4-max`) was run on Days 1-8 on 2026-12-09
in the same opencode setup as GLM 5.4 (see `glm.md` for the isolation), with
the 10-minute watchdog, which never had to act. It ran at the same time as
Qwen 4 35B-A3B; each model now has its own opencode config and sandbox (see
"Setup changes" below).

## Results

**All 16 parts correct, each on the first answer.** No help was given.

| Day | Part 1 | Part 2 | Active time | Requests | Tool calls | Output tokens (incl. reasoning) | Cost |
|----:|:--:|:--:|-----------:|--------:|-----------:|------------:|------:|
| 1 | ✅ | ✅ | 57s | 15 | 18 | 3,777 | $0.053 |
| 2 | ✅ | ✅ | 1m38s | 13 | 15 | 7,508 | $0.062 |
| 3 | ✅ | ✅ | 2m19s | 19 | 21 | 10,735 | $0.090 |
| 4 | ✅ | ✅ | 2m07s | 18 | 20 | 9,800 | $0.090 |
| 5 | ✅ | ✅ | 2m11s | 20 | 23 | 10,726 | $0.099 |
| 6 | ✅ | ✅ | 4m07s | 23 | 26 | 21,864 | $0.187 |
| 7 | ✅ | ✅ | 7m21s | 40 | 49 | 41,979 | $0.426 |
| 8 | ✅ | ✅ | 1m48s | 18 | 20 | 8,311 | $0.085 |
| **Total** | 8/8 | 8/8 | **22m28s** | **166** | **192** | **114,700** | **$1.092** |

Over Days 2-8 it cost $1.04: less than Kimi K3.1 Pro ($1.34) and every other
opencode model except the much smaller Qwen 4 35B-A3B ($0.28), at about the
same speed as Kimi K3.1 Pro. It used about twice Kimi K3.1 Pro's output, and
wrote about twice as many tests (41 against 20, 2-8 a day).

The run stopped once, after Day 1 part 1, through no fault of the model: it
recorded the day as `01` in `answers.md`, which the answer check compared as
a string against `1`. The check now compares day and part numerically, and
the run resumed with part 2 in the same session. The model saw nothing of
this.

## Cost

Cost is what opencode recorded for each request. OpenRouter has a single
provider for this model, and recomputing the cost from the session's token
counts at its listed price ($1.425 / $4.275 per million input / output
tokens, $0.071 cache reads, $1.781 cache writes) gives exactly the same
$1.092, so there is no routing variation here. Qwen 4 Max was not in
opencode's model catalog, so it was declared in `tools/opencode/opencode.json`
with those limits and prices.

Its only provider does not offer zero data retention, so the user's
OpenRouter account setting requiring ZDR had to be relaxed for this run.

## Rule compliance

No violations: no web access, no git, no paths outside the workspace, no
Python use. The watchdog logged no kills.

## Edit after the run

Its Day 8 test `letter_at_matches_simulation` checked its fast lookup against
the simulated string for the example seed and the seed from the personal
input. The personal seed was replaced with `abcdefgh`, as for Opus and Kimi
K3, and the test still passes.

## Setup changes

- Each model has its own opencode config directory (`config-NAME`), so
  several models can run at once.
- The macOS sandbox for each run now also denies every other directory under
  the opencode base: the other models' workspaces and configs, and the logs.
  Before, only opencode's own permissions and the after-the-fact audit kept a
  model out of its siblings' workspaces. Neither Qwen model ever ran into it.

## Details

Per-day tool-call lists and audits: `day-NN-qwen4max-transcripts.md`.
