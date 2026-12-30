#!/bin/bash
# cargo for a work on the shared machine: ONE compiler at a time for all copies, and none while memory is short.
# Use it instead of `cargo`, from the crate's folder:   bash <tree>/tools/work/cargo.sh test --profile work my_word
# It waits for the lock (another copy is building) and for memory, then runs cargo with the same words.
# A compiler killed for lack of memory (SIGKILL) is started again, up to 4 times.
need=${CADASTER_NEED_MB:-2500}
# CADASTER_LOCK_HELD=1: the caller holds the lock already for several steps in a row (release.sh <logs> hold)
if [ -z "$CADASTER_LOCK_HELD" ]; then
  # the check of a version goes first: while /tmp/cadaster-release.wants names a living process, a copy does not
  # queue for the lock (the lock wakes its waiters in no order, and a release waited an hour behind five copies)
  while w=$(cat /tmp/cadaster-release.wants 2>/dev/null) && [ -n "$w" ] && kill -0 "$w" 2>/dev/null; do
    echo "cargo.sh: the check of a version is waiting or running, it goes first; I look again in 30 s" >&2; sleep 30
  done
  exec 9>/tmp/cadaster-cargo.lock
  if ! flock -n 9; then echo "cargo.sh: another copy is building, waiting for it" >&2; flock 9; fi
fi
for n in 1 2 3 4; do
  while :; do
    avail=$(awk '/MemAvailable/ {print int($2/1024)}' /proc/meminfo)
    [ "$avail" -ge "$need" ] && break
    echo "cargo.sh: $avail MB available, waiting for $need" >&2; sleep 20
  done
  out=$(mktemp); cargo "$@" 2>&1 | tee "$out"; code=${PIPESTATUS[0]}
  if grep -q "SIGKILL" "$out"; then rm -f "$out"; echo "cargo.sh: the compiler was killed (memory), again in 2 minutes" >&2; sleep 120; continue; fi
  rm -f "$out"; exit $code
done
exit 1
