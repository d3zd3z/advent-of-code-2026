# Kimi K3.1 Pro (opencode + OpenRouter), Days 1-8

Kimi K3.1 Pro (`openrouter/moonshotai/kimi-k3.1-pro`) was run on Days 1-8 on
2026-12-08 in the same opencode setup as GLM 5.4 and Kimi K3 (see `glm.md`
for the isolation), with the 10-minute watchdog, which never had to act.

## Results

**All 16 parts correct, each on the first answer.** No help was given.

| Day | Part 1 | Part 2 | Active time | Requests | Tool calls | Output tokens (incl. reasoning) | Cost |
|----:|:--:|:--:|-----------:|--------:|-----------:|------------:|------:|
| 1 | ✅ | ✅ | 32s | 13 | 19 | 3,262 | $0.200 |
| 2 | ✅ | ✅ | 2m16s | 17 | 22 | 4,590 | $0.107 |
| 3 | ✅ | ✅ | 2m27s | 16 | 20 | 5,405 | $0.125 |
| 4 | ✅ | ✅ | 2m18s | 19 | 25 | 6,063 | $0.215 |
| 5 | ✅ | ✅ | 1m26s | 16 | 20 | 4,922 | $0.179 |
| 6 | ✅ | ✅ | 3m20s | 19 | 22 | 8,811 | $0.143 |
| 7 | ✅ | ✅ | 7m49s | 24 | 31 | 18,762 | $0.433 |
| 8 | ✅ | ✅ | 1m03s | 14 | 20 | 5,926 | $0.136 |
| **Total** | 8/8 | 8/8 | **21m11s** | **138** | **179** | **57,741** | **$1.538** |

The most concise of the opencode models (58K output tokens, against Kimi K3's
98K and GLM's 400K) and the fastest of them, but it wrote the fewest tests
(2-4 a day). Day 7, its hardest, took under 8 minutes and $0.43.

## Cost and provider routing

Cost is what OpenRouter reported for each request, as recorded by opencode.
OpenRouter routes each request to one of many providers, and for this model
their prices differ widely: from $0.24 / $8.15 per million input / output
tokens (the price shown on the model's listing) up to $4.73 / $23.63. The
requests here were charged at $2 / $10 (cache reads $0.20), the price most
providers ask, which comes to $1.54. At the listing's price the same tokens
would have cost $0.87. So these costs reflect OpenRouter's default routing,
not the cheapest available provider; the same caveat applies to GLM and
Kimi K3, whose per-request charges also varied by provider.

## Rule compliance

No violations: no web access, no git, no paths outside the workspace, no
Python use, and no personal input data in its code. The watchdog logged no
kills.

## Details

Per-day tool-call lists and audits: `day-NN-kimi31-transcripts.md`.
