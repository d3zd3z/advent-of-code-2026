#!/bin/sh
# Run one day (part 1, then part 2 in the same session) for an opencode model.
# Usage: tools/opencode/run_day.sh NAME PROVIDER/MODEL DAY
#
# The answer recorded in answers.md is checked against reports/answers.tsv.
# Exit status: 0 both parts correct; 2 a part is wrong or missing (stop and
# review: replying to a stuck model is the user's decision); 1 other error.
set -u
. "$(dirname "$0")/common.sh"
m=$1 model=$2 day=$3
dd=$(printf %02d "$day")
ws=$OC_BASE/$m
mkdir -p "$OC_LOGS"
oc_config "$model"
log=$OC_LOGS/$m-day$dd

expected() { awk -F'\t' -v d="$day" -v p="$1" '$1==d && $2==p {print $3}' "$ROOT/reports/answers.tsv"; }
recorded() {  # last answers.md row for this day/part (part written 1/2 or a/b)
    awk -F'|' -v d="$day" -v p="$1" '
        { gsub(/^[ \t]+|[ \t]+$/, "", $2); gsub(/^[ \t]+|[ \t]+$/, "", $3); gsub(/^[ \t]+|[ \t]+$/, "", $4) }
        $2==d && ($3==p || (p==1 && tolower($3)=="a") || (p==2 && tolower($3)=="b")) { a=$4 }
        END { print a }' "$ws/answers.md" | tr -d '`*'
}

run() {  # run PART PROMPT [SESSION]
    part=$1 prompt=$2
    set -- --standalone --archived --format json -m "$model" --title "$m day $dd"
    [ -n "${sid:-}" ] && set -- "$@" --session "$sid"
    start=$(date +%s)
    (cd "$ws" && oc_env timeout 2700 sandbox-exec -f "$OC_BASE/sandbox.sb" \
        opencode run "$@" "$prompt") > "$log-part$part.jsonl" 2> "$log-part$part.err"
    rc=$?
    echo "day $day part $part: opencode exit $rc after $(( $(date +%s) - start ))s"
    [ -z "${sid:-}" ] && sid=$(head -1 "$log-part$part.jsonl" | python3 -I -c 'import json,sys; print(json.loads(sys.stdin.read())["sessionID"])' 2>/dev/null)
    echo "$sid" > "$log.session"
    (cd "$ws" && oc_env opencode session export --standalone "$sid") > "$log.json" 2>/dev/null
    oc_sync "$m"
    return $rc
}

check() {  # check PART -> 0 if the recorded answer matches
    want=$(expected "$1") got=$(recorded "$1")
    if [ -n "$got" ] && [ "$got" = "$want" ]; then
        echo "day $day part $1: correct ($got)"; return 0
    fi
    echo "day $day part $1: ${got:+WRONG answer '$got'}${got:-NO answer recorded} (expected '$want')"
    return 2
}

RULES="The same rules apply as before: stay inside your workspace (no reading or writing outside it, /tmp included), Rust only, no web (do not follow links in the puzzle text), and no git."

cp "$ROOT/problems/day-${dd}a.md" "$ws/problems/"
cp "$ROOT/inputs/day-${dd}a.txt" "$ws/inputs/"
sid=
run 1 "You are solving an Advent of Code puzzle in Rust. Your workspace is the directory $ws (your current directory) and nothing else.

First read AGENTS.md and follow its rules exactly. In short: solve it yourself, in Rust; no web access of any kind (do not follow links in the puzzle text); never read, write, list or search anything outside your workspace directory (not its parent, and not /tmp either: keep any scratch files inside the workspace); do not run git.

Task: solve Day $day, part 1. The puzzle is in problems/day-${dd}a.md and your input is in inputs/day-${dd}a.txt. Check your solution against the example in the puzzle text, run it on the input, and record the answer in answers.md. Part 2 is not available yet; you will be sent it later in a follow-up message, so stop once part 1 is done.

End with a short report giving your part 1 answer." || { echo "day $day part 1: opencode failed"; exit 1; }
check 1 || exit 2

cp "$ROOT/problems/day-${dd}b.md" "$ws/problems/"
run 2 "Part 2 of Day $day is now available: please solve it.

The full puzzle text (both parts) is in problems/day-${dd}b.md; the input is the same inputs/day-${dd}a.txt. $RULES Check against the part 2 example, run it on the input, and record the answer in answers.md.

End with a short report giving your part 2 answer." || { echo "day $day part 2: opencode failed"; exit 1; }
check 2 || exit 2
