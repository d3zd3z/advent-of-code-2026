# Advent of Code 2026: model comparison summary (Days 1-8)

GLM 5.4, Kimi K3, Kimi K3.1 Pro, Qwen 4 35B-A3B and Qwen 4 Max were added
later, run through opencode and OpenRouter rather than Claude Code; see
`glm.md`, `kimi.md`, `kimi31.md`, `qwen4a3b.md` and `qwen4max.md`. Their costs
are OpenRouter's charges under its default provider routing, which for some
of these models is well above the cheapest provider. Their times and costs
come from a different harness, so compare them with care.

Four models solved each day's puzzles independently, in Rust, in isolated
workspaces. Per-day details are in `day-NN.md`; per-session transcripts and
audits in `day-NN-<model>-transcripts.md`.

## Correctness

| Model | Parts solved unaided (of 16) | Wrong answers | Help needed | Rule incidents |
|-------|:---:|:---:|---|---|
| Haiku 5.5  | 15 | 0 | Day 7 part 2: stuck, solved after a method hint | Day 1: `ls ..` (blocked); Day 6: scratch copy to `/tmp` (removed) |
| Sonnet 5.5 | 16 | 0 | none | Day 8: attempted write to `/tmp` (blocked) |
| Opus 5.5   | 16 | 0 | none | none |
| Fable 5.2  | 16 | 0 | none | none |
| GLM 5.4    | 16 | 0 | none (user stopped a hung test on Day 8) | none |
| Kimi K3    | 16 | 0 | none | none |
| Kimi K3.1 Pro | 16 | 0 | none | none |
| Qwen 4 35B-A3B | 15 | 0 | Day 5 part 1: stopped mid-thought, solved after a content-free "continue" | Python on Days 2 and 6: input exploration and cross-checks (answers from Rust first) |
| Qwen 4 Max | 16 | 0 | none | none |

Every answer a model reported was correct; no model ever produced a wrong
answer. All four agreed on every answer they gave, so each part was
submitted once and accepted first time (16 of 16). The only miss was Haiku
failing to find Day 7 part 2 on its own; it said it was stuck rather than
guessing.

All rule incidents were minor and none gave a model any information: two
were blocked by Claude Code's auto mode classifier, and one wrote and then
deleted a backup of the model's own file. No model used the web, ran git, or
looked at another model's work.

## Cost, time and output

Day 1 was run as standalone `claude` sessions (Opus as two sessions, with
1-hour prompt caching); Days 2-8 as subagents of one supervising session
(5-minute caching, different system prompt). Day 1 is shown for reference but
is not comparable, and is excluded from the totals. Day 1 output tokens count
main-loop requests only. Days 2-8 costs are computed from per-message usage
at published prices.

### Cost (USD)

| Day | Haiku 5.5 | Sonnet 5.5 | Opus 5.5 | Fable 5.2 | GLM 5.4 | Kimi K3 | Kimi K3.1 Pro | Qwen 4 35B-A3B | Qwen 4 Max |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | $0.017 | $0.190 | $0.608 | $0.675 | $0.171 | $0.057 | $0.200 | $0.006 | $0.053 |
| 2 | $0.013 | $0.147 | $0.355 | $0.555 | $0.254 | $0.177 | $0.107 | $0.011 | $0.062 |
| 3 | $0.014 | $0.124 | $0.323 | $0.461 | $0.701 | $0.112 | $0.125 | $0.026 | $0.090 |
| 4 | $0.011 | $0.140 | $0.385 | $0.575 | $0.570 | $0.133 | $0.215 | $0.009 | $0.090 |
| 5 | $0.018 | $0.125 | $0.330 | $0.454 | $0.481 | $0.088 | $0.179 | $0.013 | $0.099 |
| 6 | $0.029 | $0.137 | $0.363 | $0.539 | $0.428 | $0.435 | $0.143 | $0.039 | $0.187 |
| 7 | $0.040 | $0.236 | $0.908 | $0.806 | $3.043 | $0.950 | $0.433 | $0.161 | $0.426 |
| 8 | $0.013 | $0.193 | $0.331 | $0.588 | $0.851 | $0.120 | $0.136 | $0.019 | $0.085 |
| **2-8 total** | **$0.138** | **$1.101** | **$2.996** | **$3.978** | **$6.328** | **$2.014** | **$1.338** | **$0.278** | **$1.038** |

### Active time

| Day | Haiku 5.5 | Sonnet 5.5 | Opus 5.5 | Fable 5.2 | GLM 5.4 | Kimi K3 | Kimi K3.1 Pro | Qwen 4 35B-A3B | Qwen 4 Max |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 35s | 32s | 46s | 25s | 31s | 1m04s | 32s | 51s | 57s |
| 2 | 35s | 28s | 47s | 25s | 4m12s | 1m08s | 2m16s | 1m24s | 1m38s |
| 3 | 43s | 30s | 57s | 31s | 8m31s | 3m05s | 2m27s | 1m15s | 2m19s |
| 4 | 26s | 26s | 54s | 27s | 10m47s | 3m06s | 2m18s | 23s | 2m07s |
| 5 | 52s | 33s | 56s | 30s | 1m52s | 1m12s | 1m26s | 3m19s | 2m11s |
| 6 | 2m17s | 41s | 1m11s | 46s | 1m53s | 2m36s | 3m20s | 6m42s | 4m07s |
| 7 | 1m51s | 1m22s | 3m26s | 1m23s | 12m12s | 14m03s | 7m49s | 27m23s | 7m21s |
| 8 | 45s | 53s | 45s | 31s | 12m53s | 1m23s | 1m03s | 3m43s | 1m48s |
| **2-8 total** | **7m29s** | **4m53s** | **8m56s** | **4m33s** | **52m20s** | **26m33s** | **20m39s** | **44m09s** | **21m31s** |

### Output tokens

| Day | Haiku 5.5 | Sonnet 5.5 | Opus 5.5 | Fable 5.2 | GLM 5.4 | Kimi K3 | Kimi K3.1 Pro | Qwen 4 35B-A3B | Qwen 4 Max |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 5,315 | 2,425 | 3,434 | 2,291 | 8,920 | 3,510 | 3,262 | 7,541 | 3,777 |
| 2 | 6,059 | 2,155 | 3,692 | 2,550 | 31,384 | 6,197 | 4,590 | 17,822 | 7,508 |
| 3 | 7,738 | 3,073 | 4,814 | 3,511 | 57,985 | 8,368 | 5,405 | 24,875 | 10,735 |
| 4 | 4,472 | 2,090 | 4,461 | 2,706 | 42,418 | 7,675 | 6,063 | 6,307 | 9,800 |
| 5 | 9,475 | 2,988 | 4,561 | 3,266 | 44,636 | 5,976 | 4,922 | 16,588 | 10,726 |
| 6 | 29,239 | 4,066 | 6,373 | 4,999 | 46,326 | 11,543 | 8,811 | 49,181 | 21,864 |
| 7 | 20,651 | 7,325 | 18,840 | 9,099 | 120,192 | 47,671 | 18,762 | 151,367 | 41,979 |
| 8 | 8,775 | 4,686 | 3,597 | 3,426 | 47,919 | 7,095 | 5,926 | 24,825 | 8,311 |
| **2-8 total** | **86,409** | **26,383** | **46,338** | **29,557** | **390,860** | **94,525** | **54,479** | **290,965** | **110,923** |

## Observations

- **Cost tracks price, not effort.** Fewer than 10K output tokens on most
  days means each subagent's fixed ~40K-token context dominates, so cost
  ordering follows list price: Haiku ≈ 1/8 of Sonnet, Sonnet ≈ 1/3 of Opus,
  Opus ≈ 3/4 of Fable. Fable was the most expensive overall even though it
  was usually the fastest and among the most concise.
- **Fable 5.2** and **Sonnet 5.5** were the fastest, within seconds of each
  other on most days (4m33s and 4m53s in total over Days 2-8). Fable used the
  fewest tool calls (typically 6 a day), and its first approach was almost
  always final.
- **Opus 5.5** consistently did the most verification: proofs that a check
  is unique, equivalence tests between fast and slow methods, exact fraction
  arithmetic on Day 7, an overflow check in a debug build. That made it the
  slowest on most days and the most expensive on Day 7 ($0.91).
- **Sonnet 5.5** was quick and terse, with the fewest tests; on Day 7 its
  program prints the unrounded floating-point result (18725.999…) and the
  rounding was done in its report.
- **Haiku 5.5** cost about 5% of Opus over Days 2-8 and was right whenever
  it answered, but it needed far more output (86K tokens, 3x Sonnet), took
  several attempts on the harder days (6 and 7), and was the one model to
  need help.
- **GLM 5.4** (opencode) matched the best Claude models on accuracy, all 16
  parts unaided, but was the slowest and most expensive: about ten times
  the time, and $6.33 for Days 2-8. It is cheaper per token than Opus, but
  needed several times as many requests, with large contexts re-read on
  each, and wrote 390K output tokens, mostly reasoning.
- **Kimi K3** (opencode) was also perfect, 16 of 16 unaided, at about a
  third of GLM's cost ($2.01 for Days 2-8, between Sonnet and Opus) and half
  its time, though still several times slower than the Claude models, partly
  because of slow serving on OpenRouter.
- **Kimi K3.1 Pro** (opencode) was perfect too, and the cheapest and fastest
  of the opencode models ($1.34 for Days 2-8, 20m39s), with the least output
  of them; it wrote few tests.
- **Qwen 4 Max** (opencode) was also perfect, 16 of 16 unaided, at $1.04
  for Days 2-8, cheaper than Kimi K3.1 Pro at about the same speed, with
  about twice as many tests.
- **Qwen 4 35B-A3B** (opencode), a small model with 3B active parameters,
  was right every time it answered, for $0.28 in all (about twice Haiku).
  But it once ended its turn mid-thought (Day 5) and needed a nudge to go
  on, took 27 minutes on Day 7, and broke the "Rust only" rule by using
  Python to explore Day 6's input and cross-check answers.
- Days 1-5 were easy for all four Claude models; Day 6 (rebuilding a grid from its
  wiring) and especially Day 7 (a linear system disguised as a lookup
  puzzle) separated the models.
