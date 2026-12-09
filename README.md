# Advent of Code 2026 — model comparison

Each model solves the puzzles independently, in Rust, inside its own directory:

| Directory | Model  |
|-----------|--------|
| `haiku/`  | Haiku  |
| `sonnet/` | Sonnet |
| `opus/`   | Opus   |
| `fable/`  | Fable  |

Each model directory is a standalone Cargo package (`src/bin/dayNN.rs` per day,
shared helpers in `src/lib.rs`), with its own `CLAUDE.md` giving the rules and a
`.claude/settings.json` that denies web access and reads of the sibling
directories.

## Top-level layout

- `problems/day-NNx.md` — master copy of each puzzle text: `day-NNa.md` is part 1,
  `day-NNb.md` is both parts (available once part 1 is solved).
- `inputs/day-NNa.txt` — master copy of the personal puzzle input.
- `tools/fetch.sh DAY` — fetch the puzzle text (and the input, once) and
  distribute it to every model dir. Re-run after solving part 1 to get part 2.
- `tools/submit.sh [-y] DAY PART ANSWER [MODEL]` — submit an answer (asks
  first), log it to `reports/submissions.tsv`, and re-fetch on success.
- `tools/check_day.sh DAY SESSION_DIR model=ID ...` — rebuild and test every
  model's solution, write its transcript audit, classify `python3` use
  (`tools/python_use.py`); exits 1 on anything needing review, so it gates
  submission.
- `tools/transcript_report.py`, `tools/summary.py` — per-session audit and
  cost reports, and the cross-day summary tables.
- `tools/distribute.sh day-NNx` — copy a puzzle and its input into every model
  dir (called by `fetch.sh`).
- `reports/` — transcript audits, results and cost data (not visible to the
  models). `reports/answers.tsv` collects the accepted answers shown on each
  day's page, for grading.

The tools use the adventofcode.com session cookie in `~/.config/aoc/cookies.txt`
(Netscape format, as exported from the browser; override with `AOC_COOKIES`).
It must never be committed or placed inside a model directory. Requests identify
themselves with a User-Agent naming this repository.

Results so far: `reports/summary.md`.

## Adding a day

1. `tools/fetch.sh NN` — fetches part 1 and the input, then distributes them.
2. Run each model from inside its own directory, e.g. `cd opus && claude --model opus`.
3. Submit the first answer with `tools/submit.sh`; on success it fetches part 2
   and distributes it.
4. Run each model again for part 2.

## Other models (opencode)

Models outside Claude run through opencode and OpenRouter, in workspaces
outside this repository (`../2026-opencode/NAME`) under a macOS sandbox; see
`reports/glm.md` for why. Their code and answers are copied into `NAME/`
here after each run.

- `tools/opencode/setup.sh NAME` — create the workspace and its repo copy.
- `tools/opencode/run_days.sh NAME PROVIDER/MODEL FROM TO` — run days in
  order (part 1, then part 2 in the same session), checking each answer
  against `reports/answers.tsv`; stops at the first wrong or missing answer.
  A watchdog stops any program the model runs from its `target/` directory
  after 10 minutes (`OC_KILL_AFTER`), so a runaway test can't stall a run;
  `tools/opencode/test_watchdog.sh` tests it. Each model has its own config
  (`config-NAME`) and sandbox profile, which also denies the other models'
  workspaces, so several models can run at once.
- To resume a day that stopped (only with the user's agreement), run
  `run_day.sh` alone with `OC_SESSION=<its session>` and `OC_START=2` (go on
  to part 2) or `OC_START=nudge` (send "Please continue with the task."), then
  `run_days.sh` from the next day.
- `tools/opencode/oc_report.py NAME DAY...` — transcript reports and audit.
