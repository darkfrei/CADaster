#!/bin/bash
# a new copy for a work:   bash tools/work/copy.sh <name> [<folder of a finished copy whose built files may be moved in>]
# Makes <work>/<name> (the tree without built files), <work>/<name>.base (the same, never touched: for `changed.sh`
# and for the merge), puts RULES.md and an empty progress.txt into the copy and prints what is left to do.
set -e
tree=$(cd "$(dirname "$0")/../.." && pwd); work=${CADASTER_WORK:-/home/claude/work}; name=$1; from=$2
[ -n "$name" ] || { echo "copy.sh <name> [<finished copy>]"; exit 2; }
[ -e "$work/$name" ] && { echo "$work/$name exists already"; exit 2; }
for d in "$name" "$name.base"; do mkdir -p "$work/$d"; (cd "$tree" && tar --exclude=target --exclude=.git -cf - .) | (cd "$work/$d" && tar -xf -); done
chmod -R a-w "$work/$name.base"
cp "$tree/tools/work/RULES.md" "$work/$name/RULES.md"; : > "$work/$name/progress.txt"
if [ -n "$from" ] && [ -d "$from/crates/app/target" ]; then mv "$from/crates/app/target" "$work/$name/crates/app/target"; echo "built files moved in from $from"; else echo "NO built files: the first build takes about 15 minutes"; fi
echo "copy: $work/$name   base: $work/$name.base   version: $(grep -m1 '^version' "$tree/crates/app/Cargo.toml")"
echo "left to do: write $work/$name/BRIEF.md (the task only; the rules are in RULES.md)"
