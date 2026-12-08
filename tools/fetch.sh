#!/bin/sh
# Fetch a day's puzzle text (and input, once) and distribute it to the models.
#
# Usage: tools/fetch.sh DAY        e.g. tools/fetch.sh 1
#
# Before part 1 is solved, writes problems/day-NNa.md (part 1 text).
# Once part 1 is solved, also writes problems/day-NNb.md (both parts).
# The input is fetched only if inputs/day-NNa.txt does not exist yet.
# Accepted answers shown on the page are recorded in reports/answers.tsv.
set -eu
. "$(dirname "$0")/common.sh"

[ $# -eq 1 ] || { echo "usage: $0 DAY" >&2; exit 1; }
day=$(printf '%d' "$1")
nn=$(printf '%02d' "$day")
cd "$ROOT"

page="$CACHE/day-$nn.html"
aoc_curl "$BASE/day/$day" "$page"
parts=$(page_tool count "$page")
[ "$parts" -ge 1 ] || { echo "no puzzle text found on day $day page" >&2; exit 1; }

new=""
write_problem() {   # write_problem SUFFIX PARTS
    f="problems/day-$nn$1.md"
    tmp="$CACHE/day-$nn$1.md"
    {
        echo "<!-- Source: $BASE/day/$day (part$( [ "$2" -gt 1 ] && echo "s 1-$2" || echo " 1")) -->"
        echo
        page_tool markdown "$page" "$2"
    } > "$tmp"
    if [ -f "$f" ] && cmp -s "$tmp" "$f"; then
        echo "$f unchanged"
    else
        mv "$tmp" "$f"; echo "wrote $f"
    fi
    new="$new day-$nn$1"
}
write_problem a 1
[ "$parts" -ge 2 ] && write_problem b 2

input="inputs/day-${nn}a.txt"
if [ ! -f "$input" ]; then
    aoc_curl "$BASE/day/$day/input" "$input"
    echo "wrote $input ($(wc -l < "$input" | tr -d ' ') lines)"
fi

record_answers "$day" "$page"
"$TOOLS/distribute.sh" $new
