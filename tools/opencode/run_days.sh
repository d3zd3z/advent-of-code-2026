#!/bin/sh
# Run days FROM..TO in order; stop at the first day needing review.
# Usage: tools/opencode/run_days.sh NAME PROVIDER/MODEL FROM TO
set -u
d=$3
while [ "$d" -le "$4" ]; do
    "$(dirname "$0")/run_day.sh" "$1" "$2" "$d"; rc=$?
    [ $rc -ne 0 ] && { echo "STOPPED at day $d (status $rc)"; exit $rc; }
    d=$((d + 1))
done
echo "ALL DONE: days $3-$4"
