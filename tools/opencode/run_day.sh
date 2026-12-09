#!/bin/sh
# Run one day (part 1, then part 2 in the same session) for an opencode model.
# Usage: tools/opencode/run_day.sh NAME PROVIDER/MODEL DAY
#
# The answer recorded in answers.md is checked against reports/answers.tsv.
# Exit status: 0 both parts correct; 2 a part is wrong or missing (stop and
# review: replying to a stuck model is the user's decision); 1 other error.
#
# To resume a day that stopped, give its session in OC_SESSION and set
# OC_START to 2 (go straight to part 2) or nudge (send OC_NUDGE, by default
# "Please continue with the task.", then check part 1 and go on to part 2).
# Only do so with the user's agreement, and note it in the report.
set -u
. "$(dirname "$0")/common.sh"
m=$1 model=$2 day=$3
dd=$(printf %02d "$day")
ws=$OC_BASE/$m
mkdir -p "$OC_LOGS"
oc_config "$m" "$model"
log=$OC_LOGS/$m-day$dd

expected() { awk -F'\t' -v d="$day" -v p="$1" '$1==d && $2==p {print $3}' "$ROOT/reports/answers.tsv"; }
recorded() {  # last answers.md row for this day/part (part written 1/2 or a/b)
    awk -F'|' -v d="$day" -v p="$1" '
        { gsub(/^[ \t]+|[ \t]+$/, "", $2); gsub(/^[ \t]+|[ \t]+$/, "", $3); gsub(/^[ \t]+|[ \t]+$/, "", $4) }
        ($2+0)==(d+0) && (($3+0)==(p+0) || (p==1 && tolower($3)=="a") || (p==2 && tolower($3)=="b")) { a=$4 }
        END { print a }' "$ws/answers.md" | tr -d '`*'
}

# Watchdog: stop a program the model runs from target/ (a solution or test
# binary) once it has run for 10 minutes, since a runaway program otherwise
# leaves the model waiting on it until the 45-minute limit. Only descendants
# of this run's opencode process are considered. The model sees the program
# end as killed; each kill is logged, printed, and noted in the report.
KILL_AFTER=${OC_KILL_AFTER:-600}
watchdog() {  # watchdog ROOT_PID LOG
    while sleep "${OC_WATCH_EVERY:-20}"; do
        ps -axo pid=,ppid=,etime=,command= | awk -v root="$1" -v lim="$KILL_AFTER" '
            { pid[NR] = $1; parent[$1] = $2; et[NR] = $3; exe[NR] = $4 }
            END {
                for (i = 1; i <= NR; i++) {
                    if (index(exe[i], "target/") == 0) continue
                    q = parent[pid[i]]; mine = 0
                    for (h = 0; h < 64 && q != "" && q > 1; h++) {
                        if (q == root) { mine = 1; break }
                        q = parent[q]
                    }
                    if (!mine) continue
                    n = split(et[i], a, /[-:]/)
                    s = a[n] + a[n-1] * 60
                    if (n >= 3) s += a[n-2] * 3600
                    if (n >= 4) s += a[n-3] * 86400
                    if (s >= lim) print pid[i], et[i], exe[i]
                }
            }' | while read -r pid el exe; do
            if [ -n "${OC_WATCH_DRY:-}" ]; then
                echo "watchdog would kill $pid $exe after $el" >> "$2"
            else
                kill "$pid" 2>/dev/null && echo "watchdog killed $exe after $el" >> "$2"
            fi
        done
    done
}

run() {  # run PART PROMPT [SESSION] (the watchdog above runs alongside)
    part=$1 prompt=$2
    set -- --standalone --archived --format json -m "$model" --title "$m day $dd"
    [ -n "${sid:-}" ] && set -- "$@" --session "$sid"
    start=$(date +%s)
    : > "$log-part$part.watchdog"
    (cd "$ws" && oc_env "$m" timeout 2700 sandbox-exec -f "$OC_BASE/sandbox-$m.sb" \
        opencode run "$@" "$prompt") > "$log-part$part.jsonl" 2> "$log-part$part.err" &
    oc=$!
    watchdog "$oc" "$log-part$part.watchdog" & wd=$!
    wait "$oc"; rc=$?
    kill "$wd" 2>/dev/null; wait "$wd" 2>/dev/null
    [ -s "$log-part$part.watchdog" ] && sed "s/^/day $day part $part: /" "$log-part$part.watchdog"
    echo "day $day part $part: opencode exit $rc after $(( $(date +%s) - start ))s"
    [ -z "${sid:-}" ] && sid=$(head -1 "$log-part$part.jsonl" | python3 -I -c 'import json,sys; print(json.loads(sys.stdin.read())["sessionID"])' 2>/dev/null)
    echo "$sid" > "$log.session"
    (cd "$ws" && oc_env "$m" opencode session export --standalone "$sid") > "$log.json" 2>/dev/null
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
sid=${OC_SESSION:-}
case ${OC_START:-1} in
1)
run 1 "You are solving an Advent of Code puzzle in Rust. Your workspace is the directory $ws (your current directory) and nothing else.

First read AGENTS.md and follow its rules exactly. In short: solve it yourself, in Rust; no web access of any kind (do not follow links in the puzzle text); never read, write, list or search anything outside your workspace directory (not its parent, and not /tmp either: keep any scratch files inside the workspace); do not run git.

Task: solve Day $day, part 1. The puzzle is in problems/day-${dd}a.md and your input is in inputs/day-${dd}a.txt. Check your solution against the example in the puzzle text, run it on the input, and record the answer in answers.md. Part 2 is not available yet; you will be sent it later in a follow-up message, so stop once part 1 is done.

End with a short report giving your part 1 answer." || { echo "day $day part 1: opencode failed"; exit 1; }
check 1 || exit 2
    ;;
nudge)
    [ -n "$sid" ] || { echo "OC_START=nudge needs OC_SESSION" >&2; exit 1; }
    run 1-nudge "${OC_NUDGE:-Please continue with the task.}" || { echo "day $day part 1: opencode failed"; exit 1; }
    check 1 || exit 2 ;;
2)
    [ -n "$sid" ] || { echo "OC_START=2 needs OC_SESSION" >&2; exit 1; } ;;
*) echo "unknown OC_START '$OC_START'" >&2; exit 1 ;;
esac

cp "$ROOT/problems/day-${dd}b.md" "$ws/problems/"
run 2 "Part 2 of Day $day is now available: please solve it.

The full puzzle text (both parts) is in problems/day-${dd}b.md; the input is the same inputs/day-${dd}a.txt. $RULES Check against the part 2 example, run it on the input, and record the answer in answers.md.

End with a short report giving your part 2 answer." || { echo "day $day part 2: opencode failed"; exit 1; }
check 2 || exit 2
