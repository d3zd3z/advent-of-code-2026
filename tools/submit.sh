#!/bin/sh
# Submit an answer to adventofcode.com.
#
# Usage: tools/submit.sh [-y] DAY PART ANSWER [MODEL]
#
# Asks for confirmation unless -y is given. A wrong answer earns a timeout
# from the site, so check the answer first. Each attempt is logged to
# reports/submissions.tsv (with MODEL, if given).
set -eu
. "$(dirname "$0")/common.sh"

yes=""
[ "${1:-}" = "-y" ] && { yes=1; shift; }
[ $# -ge 3 ] || { echo "usage: $0 [-y] DAY PART ANSWER [MODEL]" >&2; exit 1; }
day=$(printf '%d' "$1"); part=$2; answer=$3; model=${4:-}
case $part in 1|2) ;; *) echo "PART must be 1 or 2" >&2; exit 1 ;; esac

if [ -z "$yes" ]; then
    printf 'Submit "%s" for day %s part %s? [y/N] ' "$answer" "$day" "$part"
    read -r reply
    case $reply in y|Y|yes) ;; *) echo "not submitted"; exit 1 ;; esac
fi

nn=$(printf '%02d' "$day")
reply="$CACHE/submit-$nn-$part.html"
aoc_curl "$BASE/day/$day/answer" "$reply" \
    --data-urlencode "level=$part" --data-urlencode "answer=$answer"
msg=$(page_tool response "$reply")
echo "$msg"

case $msg in
    *"That's the right answer"*) result=correct ;;
    *"not the right answer"*) result=wrong ;;
    *"answer too recently"*) result=rate-limited ;;
    *"right level"*) result=already-solved ;;
    *) result=unknown ;;
esac
log="$ROOT/reports/submissions.tsv"
[ -f "$log" ] || printf 'time\tday\tpart\tanswer\tmodel\tresult\n' > "$log"
printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$(date '+%Y-%m-%dT%H:%M:%S')" \
    "$day" "$part" "$answer" "$model" "$result" >> "$log"

if [ "$result" = correct ]; then
    echo "refreshing day $day page..."
    "$TOOLS/fetch.sh" "$day"
fi
