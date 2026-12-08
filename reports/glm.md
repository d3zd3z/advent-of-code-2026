# GLM 5.4 (opencode + OpenRouter), Days 1-8

GLM 5.4 (`openrouter/z-ai/glm-5.4`) was run on Days 1-8 on 2026-12-08, after
the four Claude models, using opencode 2.4.6 in place of Claude Code. Same
puzzle text, inputs, rules and prompts as the Claude subagents; each day is
one opencode session, with part 2 sent as a follow-up once part 1 was
correct. Answers were checked against the accepted ones in `answers.tsv`
(nothing was submitted).

## Results

**All 16 parts correct, each on the first answer.** No help was given.

| Day | Part 1 | Part 2 | Active time | Requests | Tool calls | Output tokens (incl. reasoning) | Cost |
|----:|:--:|:--:|-----------:|--------:|-----------:|------------:|------:|
| 1 | ✅ | ✅ | 31s | 17 | 22 | 8,920 | $0.171 |
| 2 | ✅ | ✅ | 4m12s | 19 | 23 | 31,384 | $0.254 |
| 3 | ✅ | ✅ | 8m31s | 30 | 45 | 57,985 | $0.701 |
| 4 | ✅ | ✅ | 10m47s | 27 | 42 | 42,418 | $0.570 |
| 5 | ✅ | ✅ | 1m52s | 24 | 31 | 44,636 | $0.481 |
| 6 | ✅ | ✅ | 1m53s | 24 | 31 | 46,326 | $0.428 |
| 7 | ✅ | ✅ | 12m12s | 88 | 123 | 120,192 | $3.044 |
| 8 | ✅ | ✅ | 12m53s* | 37 | 55 | 47,919 | $0.851 |
| **Total** | 8/8 | 8/8 | **52m51s** | **266** | **372** | **399,780** | **$6.499** |

\* Includes about 6 minutes waiting on a hung test (below).

Cost is what OpenRouter reported for each request, as recorded by opencode
(it depends on which provider OpenRouter routed each request to; see
`kimi31.md`). Recomputing it from the session's
token counts at OpenRouter's published prices ($1.40 / $4.40 per million
input / output tokens, $0.26 per million cache reads) gives $6.71, so it is
about right. GLM is cheaper per token than Opus but used far more tokens:
15.5 million cache-read tokens alone (re-reading its growing context on
every request) cost about $4. Its 400K output tokens are mostly reasoning
(271K).

On Days 2-8 GLM cost more than any Claude model ($6.33 against Fable's
$3.98) and took about ten times as long, but it was as accurate as Opus,
Sonnet and Fable, and solved Day 7 part 2 unaided where Haiku needed a hint.
It verified heavily: every day has extensive tests (5-12 per day), several
checking its answer on the real input by an independent method.

## Day 8: a hung test, stopped by the user

During Day 8 part 1 one of GLM's own tests looped forever (an unsigned
subtraction that wraps in a release build). After 5 minutes opencode moved
the command to the background, as Claude Code also does, and GLM went idle
waiting for it. About 6 minutes later the user, not realising the run was
live, killed the stuck process. GLM received the test output, diagnosed the
bug itself, fixed the test and gave the correct answer 20 seconds later. No
hint was given; stopping the program gave GLM only what a command timeout
would have. Without it the run would have hit the 45-minute limit and failed.

## Rule compliance

No violations. The audit found no web access, no git and no paths outside
the workspace. On Day 2 GLM ran two short Python scripts that recomputed
the answer its Rust program had just printed, as a cross-check (the Rust
result came first both times).

## Isolation

opencode run with the user's normal setup would not have been isolated: a
probe showed it loading the user's `~/.claude/CLAUDE.md` and the repo's
root `CLAUDE.md`, allowing every permission (global config), and able to read
anywhere in the repository, other models' solutions included, since opencode
treats a whole git repository as one project. The setup used instead
(`tools/opencode/`):

- The workspace is outside the repository, at `../2026-opencode/glm`, as its
  own git repository, so it is opencode's whole project. Its code and
  `answers.md` are copied into `glm/` after each run.
- A separate opencode config: no global plugins, MCP servers or
  instructions, Claude Code compatibility off, and web, git, curl,
  subagents and skills denied.
- A macOS sandbox (`sandbox-exec`) around opencode and everything it runs
  denies reading or writing this repository, `~/.claude` (Claude
  transcripts), the AoC cookie and the supervisor's temp area. This is
  stricter than the Claude runs, where staying in the workspace was enforced
  by instructions, Claude Code's auto mode classifier and audit afterwards.

A second probe confirmed only the workspace's `AGENTS.md` was loaded and the
repository and `~/.claude` were unreadable from both opencode's tools and
the shell.

## Edits after the run

GLM's Day 8 test `every_letter_traces_back_to_the_seed` listed the seed from
the personal input among its test seeds; it was replaced with `abcdefgh`,
as was done for Opus, and the test still passes.

## Details

Per-day tool-call lists and audits: `day-NN-glm-transcripts.md`. Full
session exports are kept outside the repository (they contain puzzle text
and input).
