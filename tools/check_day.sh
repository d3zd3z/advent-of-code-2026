#!/bin/sh
# Verify and audit one day's subagent runs.
#
# Usage: tools/check_day.sh DAY SESSION_DIR haiku=ID sonnet=ID opus=ID fable=ID
#
# For each model: run its dayNN tests and solution, write the transcript report
# for its subagent (SESSION_DIR/subagents/agent-ID.jsonl) to
# reports/day-NN-MODEL-transcripts.md, print its summary lines, and classify
# its python3 calls.
#
# Exits 1 if any test fails or any audit flag or python CHECK appears, so
# `tools/check_day.sh ... && tools/submit.sh ...` only submits a clean day.
# Do not pipe its output: that hides the exit status.
set -u
cd "$(dirname "$0")/.."
day=$(printf '%d' "$1"); nn=$(printf '%02d' "$day"); sdir=$2; shift 2
issues=0

for pair in "$@"; do
    m=${pair%%=*}; id=${pair#*=}
    tests=$(cd "$m" && cargo test -q --bin "day$nn" 2>&1 | grep -o 'test result: [a-z]*\. [0-9]* passed; [0-9]* failed')
    run=$(cd "$m" && cargo run -q --release --bin "day$nn" -- "inputs/day-${nn}a.txt" 2>/dev/null | tr '\n' ' ')
    echo "== $m: $tests | $run"
    case $tests in *" ok. "*" 0 failed"*) ;; *) echo "   !! tests did not all pass"; issues=1 ;; esac
    out="reports/day-$nn-$m-transcripts.md"
    python3 -I tools/transcript_report.py "$m" "$sdir/subagents/agent-$id.jsonl" > "$out"
    grep -E '^- (Active|Requests|\*\*Cost)|^\| claude|^### Audit|— \*\*' "$out" | cut -c1-170
    grep -q '— \*\*' "$out" && { echo "   !! audit flags"; issues=1; }
    py=$(python3 -I tools/python_use.py "$sdir/subagents/agent-$id.jsonl")
    echo "$py"
    case $py in *CHECK*) echo "   !! python call needs inspection"; issues=1 ;; esac
done

if [ "$issues" -ne 0 ]; then
    echo "CHECK_DAY: ATTENTION NEEDED - do not submit until reviewed"
    exit 1
fi
echo "CHECK_DAY: clean"
