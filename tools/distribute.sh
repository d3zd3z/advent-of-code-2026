#!/bin/sh
# Copy a puzzle's text and input into every model's workspace.
#
# Usage: tools/distribute.sh day-01a [day-01b ...]
#
# Expects problems/<name>.md and inputs/<name>.txt (or <name>.txt at the top
# level, which is then moved into inputs/). If a part-2 problem has no input of
# its own, the part-1 input for that day is used.
set -eu
cd "$(dirname "$0")/.."
MODELS="haiku sonnet opus fable"

for name in "$@"; do
    prob="problems/$name.md"
    [ -f "$prob" ] || { echo "missing $prob" >&2; exit 1; }

    if [ -f "$name.txt" ] && [ ! -f "inputs/$name.txt" ]; then
        mv "$name.txt" "inputs/$name.txt"
    fi
    input="inputs/$name.txt"
    if [ ! -f "$input" ]; then
        base="${name%?}a"   # day-01b -> day-01a
        input="inputs/$base.txt"
        [ -f "$input" ] || { echo "missing input for $name" >&2; exit 1; }
    fi

    for m in $MODELS; do
        cp "$prob" "$m/problems/"
        cp "$input" "$m/inputs/"
    done
    echo "distributed $name ($prob, $input)"
done
