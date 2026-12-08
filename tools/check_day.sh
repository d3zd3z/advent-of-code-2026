#!/bin/sh
# Verify and audit one day's subagent runs.
#
# Usage: tools/check_day.sh DAY SESSION_DIR haiku=ID sonnet=ID opus=ID fable=ID
#
# For each model: run its dayNN tests and solution, then write the transcript
# report for its subagent (SESSION_DIR/subagents/agent-ID.jsonl) to
# reports/day-NN-MODEL-transcripts.md and print the summary lines.
set -eu
cd "$(dirname "$0")/.."
day=$(printf '%d' "$1"); nn=$(printf '%02d' "$day"); sdir=$2; shift 2

for pair in "$@"; do
    m=${pair%%=*}; id=${pair#*=}
    printf '== %s: ' "$m"
    (cd "$m" && cargo test -q --bin "day$nn" 2>&1 | grep -o 'test result: [a-z]*\. [0-9]* passed; [0-9]* failed' | tr '\n' ' ';
     cargo run -q --release --bin "day$nn" -- "inputs/day-${nn}a.txt" 2>/dev/null | tr '\n' ' ') || true
    echo
    out="reports/day-$nn-$m-transcripts.md"
    python3 -I tools/transcript_report.py "$m" "$sdir/subagents/agent-$id.jsonl" > "$out"
    grep -E '^- (Active|Requests|\*\*Cost)|^\| claude|^### Audit|— \*\*' "$out" | cut -c1-170
    python3 -I tools/python_use.py "$sdir/subagents/agent-$id.jsonl"
done
