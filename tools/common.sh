# Shared settings for the tools that talk to adventofcode.com. Sourced, not run.
YEAR=2026
BASE="https://adventofcode.com/$YEAR"
COOKIES="${AOC_COOKIES:-$HOME/.config/aoc/cookies.txt}"
UA="github.com/d3zd3z/advent-of-code-2026 (tools/fetch.sh, curl)"
TOOLS="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(dirname "$TOOLS")"
CACHE="$ROOT/.cache"

[ -r "$COOKIES" ] || { echo "no cookie file at $COOKIES" >&2; exit 1; }
mkdir -p "$CACHE"

# aoc_curl URL OUTFILE [curl args...]: fail on HTTP errors.
aoc_curl() {
    url=$1; out=$2; shift 2
    curl -sS --fail -A "$UA" -b "$COOKIES" -o "$out" "$@" "$url"
}

page_tool() { python3 -I "$TOOLS/aoc_page.py" "$@"; }

# Record accepted answers shown on a day page into reports/answers.tsv.
record_answers() {
    day=$1; page=$2
    log="$ROOT/reports/answers.tsv"
    [ -f "$log" ] || printf 'day\tpart\tanswer\n' > "$log"
    part=1
    page_tool answers "$page" | while IFS= read -r ans; do
        if ! grep -q "^$day	$part	" "$log"; then
            printf '%s\t%s\t%s\n' "$day" "$part" "$ans" >> "$log"
            echo "recorded accepted answer: day $day part $part"
        fi
        part=$((part + 1))
    done
}
