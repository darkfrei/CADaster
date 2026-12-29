#!/bin/bash
# frees the disk of stale build caches:   bash tools/work/clean.sh [<folder with the copies>]   (default: the folder beside the tree)
# A copy that takes over the built files of an earlier one (copy.sh <name> <finished copy>) also takes over every old
# cache: after a day target/work/incremental of one copy held 18 GB, of which 14 GB belonged to states of the source
# that no longer exist. Removes, in every crates/*/target of every copy: folders of incremental that nothing touched
# for 4 hours, and test programs (deps/cadaster-<hash>) older than 5 hours. A build that runs is not hurt: what it
# uses is newer than that.
where=${1:-$(cd "$(dirname "$0")/../../.." && pwd)/work}
before=$(df --output=avail -BG "$where" | tail -1)
for inc in "$where"/*/crates/*/target/*/incremental; do
  [ -d "$inc" ] && find "$inc" -maxdepth 1 -mindepth 1 -mmin +240 -exec rm -rf {} +
done
for deps in "$where"/*/crates/*/target/*/deps; do
  [ -d "$deps" ] && find "$deps" -maxdepth 1 -type f -regex '.*/[a-z_]+-[0-9a-f]+' -mmin +300 -exec rm -f {} +
done
echo "free before: $before   after: $(df --output=avail -BG "$where" | tail -1)"
