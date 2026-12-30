#!/bin/bash
# the lead's check of the tree before a version:   setsid nohup bash tools/work/release.sh <folder for the logs> &
# release build, ALL tests of the app, the tests of the kernel, the Windows build; each step takes the lock of
# cargo.sh by itself, so a copy that builds gets its turn between the steps. Each log ends with its word DONE.
tree=$(cd "$(dirname "$0")/../.." && pwd); logs=${1:?a folder for the logs}; mkdir -p "$logs"; c="bash $tree/tools/work/cargo.sh"
# a second word `hold`: the lock is taken ONCE and kept over build, tests, kernel tests and the Windows build (about
# 40 minutes in which no copy compiles), instead of queueing anew before each step behind every copy (the check of
# 0.0.121 took two hours that way). The examples at the end need no compiler: the lock is given back before them.
if [ "$2" = "hold" ] && [ -z "$CADASTER_LOCK_HELD" ]; then
  echo $$ > /tmp/cadaster-release.wants   # the copies' cargo.sh let this check go first while this process lives
  exec 8>/tmp/cadaster-cargo.lock; echo "waiting for the lock $(date +%H:%M)" > "$logs/chain.log"; flock 8
  echo "lock held from $(date +%H:%M)" >> "$logs/chain.log"; export CADASTER_LOCK_HELD=1
fi
cd "$tree/crates/app"
$c build --release > "$logs/build.log" 2>&1; echo "BUILD-DONE $?" >> "$logs/build.log"
$c test --release -- --include-ignored > "$logs/tests.log" 2>&1; echo "TEST-DONE $?" >> "$logs/tests.log"
cd ../kernel; $c test --release > "$logs/kernel.log" 2>&1; echo "K-DONE $?" >> "$logs/kernel.log"
cd ../app; $c zigbuild --release --target x86_64-pc-windows-gnu > "$logs/windows.log" 2>&1; echo "ZIG-DONE $?" >> "$logs/windows.log"
if [ -n "$CADASTER_LOCK_HELD" ]; then exec 8>&-; unset CADASTER_LOCK_HELD; rm -f /tmp/cadaster-release.wants; echo "lock given back $(date +%H:%M)" >> "$logs/chain.log"; fi
mkdir -p "$logs/ex"; cd "$tree" && bash tools/exloop.sh "$tree/crates/app/target/release/cadaster" "$logs/ex" > "$logs/examples.txt" 2>&1
cmp -s "$logs/examples.txt" "$tree/tools/work/examples-kept.txt" && echo "EXAMPLES-SAME" >> "$logs/examples.txt" || echo "EXAMPLES-DIFFER (diff against tools/work/examples-kept.txt)" >> "$logs/examples.txt"
