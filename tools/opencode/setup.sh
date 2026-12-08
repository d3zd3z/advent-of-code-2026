#!/bin/sh
# Create an opencode solver workspace (outside the repo) and its repo copy.
# Usage: tools/opencode/setup.sh NAME     e.g. glm
set -eu
. "$(dirname "$0")/common.sh"
m=$1
ws=$OC_BASE/$m
[ -e "$ws" ] && { echo "$ws already exists" >&2; exit 1; }
mkdir -p "$ws/src/bin" "$ws/problems" "$ws/inputs" "$OC_LOGS"
sed "s/aoc2026-haiku/aoc2026-$m/" "$ROOT/haiku/Cargo.toml" > "$ws/Cargo.toml"
cp "$ROOT/haiku/src/lib.rs" "$ws/src/lib.rs"
cp "$OC_TOOLS/AGENTS.md" "$ws/AGENTS.md"
printf '# Answers\n\n| Day | Part | Answer |\n|-----|------|--------|\n' > "$ws/answers.md"
printf 'target/\n' > "$ws/.gitignore"
# Its own (empty) git repo makes the workspace opencode's project root, so
# only its AGENTS.md is loaded and its file tools stop at its boundary. The
# model itself is not allowed to run git.
git -C "$ws" init -q
oc_sync "$m"
echo "created $ws (repo copy: $m/)"
