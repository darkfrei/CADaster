#!/bin/bash
# what this copy changed against its base:   bash tools/work/changed.sh [-l]      (from anywhere inside the copy)
# without -l: the files; with -l: the changed lines too. Built files, pictures and scratch are left out.
here=$(cd "$(dirname "$0")/../.." && pwd); base="$here.base"
[ -d "$base" ] || { echo "no base beside this copy ($base)"; exit 2; }
if [ "$1" = "-l" ]; then diff -ru -x target -x pictures -x scratch -x progress.txt -x BRIEF.md -x RULES.md "$base" "$here"
else diff -rq -x target -x pictures -x scratch -x progress.txt -x BRIEF.md -x RULES.md "$base" "$here" | sed "s|$base|base|g; s|$here|.|g"; fi
