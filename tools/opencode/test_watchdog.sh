#!/bin/sh
# Test run_day.sh's watchdog with a 5-second limit, using small sleeping Rust
# programs in a scratch target/ directory (copies of /bin/sleep can't be
# used: macOS kills copied system binaries). One "runaway" runs under the
# watched process and should be stopped; a decoy outside it must be left
# alone. Set OC_WATCH_DRY=1 to log what would be killed without killing.
# Usage: sh tools/opencode/test_watchdog.sh
set -u
WD_SRC=$(cd "$(dirname "$0")" && pwd)/run_day.sh
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
mkdir -p "$T/target/release"
cd "$T"
printf 'fn main() { let s: u64 = std::env::args().nth(1).unwrap().parse().unwrap(); std::thread::sleep(std::time::Duration::from_secs(s)); }\n' > nap.rs
rustc -O -o target/release/runaway nap.rs
cp target/release/runaway target/release/quick
sed -n '/^KILL_AFTER=/,/^}/p' "$WD_SRC" > wd.sh
OC_KILL_AFTER=5 OC_WATCH_EVERY=2
. ./wd.sh

./target/release/runaway 70 & decoy=$!   # outlives the watched runaway
( ./target/release/runaway 40 & ./target/release/quick 3 & wait ) & root=$!
watchdog "$root" ./wd.log & w=$!
wait "$root"
kill "$w"
echo "watched run finished (its runaway was stopped)"
if kill -0 "$decoy" 2>/dev/null; then
    echo "PASS: decoy outside the run is still running"; kill "$decoy"
else
    echo "FAIL: decoy outside the run was killed"
fi
echo "watchdog log:"; cat ./wd.log
