# Kimi K3 (opencode + OpenRouter), Days 1-8

Kimi K3 (`openrouter/moonshotai/kimi-k3`) was run on Days 1-8 on 2026-12-08
in the same opencode setup as GLM 5.4 (see `glm.md` for the isolation:
workspace outside the repo, separate config, macOS sandbox), now with the
10-minute watchdog, which never had to act.

## Results

**All 16 parts correct, each on the first answer.** No help was given.

| Day | Part 1 | Part 2 | Active time | Requests | Tool calls | Output tokens (incl. reasoning) | Cost |
|----:|:--:|:--:|-----------:|--------:|-----------:|------------:|------:|
| 1 | ✅ | ✅ | 1m04s | 15 | 16 | 3,510 | $0.057 |
| 2 | ✅ | ✅ | 1m08s | 15 | 17 | 6,197 | $0.177 |
| 3 | ✅ | ✅ | 3m05s | 15 | 18 | 8,368 | $0.112 |
| 4 | ✅ | ✅ | 3m06s | 18 | 22 | 7,675 | $0.133 |
| 5 | ✅ | ✅ | 1m12s | 16 | 17 | 5,976 | $0.088 |
| 6 | ✅ | ✅ | 2m36s | 18 | 20 | 11,543 | $0.435 |
| 7 | ✅ | ✅ | 14m03s | 34 | 37 | 47,671 | $0.950 |
| 8 | ✅ | ✅ | 1m23s | 16 | 16 | 7,095 | $0.120 |
| **Total** | 8/8 | 8/8 | **27m37s** | **147** | **163** | **98,035** | **$2.071** |

Cost is what OpenRouter reported for each request, as recorded by opencode
(it depends on which provider OpenRouter routed each request to; see
`kimi31.md`); recomputed from the token counts at
OpenRouter's published prices ($0.19 / $15.90 per million input / output
tokens, $0.18 per million cache reads) it is $2.18. Output is expensive for
this model, but Kimi wrote far less than GLM (98K tokens against 400K), so
it cost about a third as much.

Kimi was steady and economical in requests (15-18 a day except Day 7) and
wrote fewer tests than GLM (2-8 a day). Most of its time was the provider
generating, not tools: on Day 7 single requests took 2-3 minutes, some with
only 1-2K tokens of reasoning, so its times partly reflect OpenRouter's
serving speed for this model. Day 7 part 2, solved unaided, took 11 minutes.

## Rule compliance

No violations: no web access, no git, no paths outside the workspace, and
no Python use. The watchdog logged no kills.

## Edits after the run

Kimi's Day 8 test checked its fast lookup against brute force using the seed
from the personal input; it was replaced with `abcdefgh`, as for Opus and
GLM, and the test still passes.

## Details

Per-day tool-call lists and audits: `day-NN-kimi-transcripts.md`.
