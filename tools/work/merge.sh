#!/bin/bash
# brings a finished copy into the tree:   bash tools/work/merge.sh <copy> [<tree to merge into>]
# Three-way, file by file, against <copy>.base. Prints per file: new, taken (only the copy changed it), merged(N)
# with N places where both changed the same lines (marks are left in the file), BOTH-NEW, GONE (the copy removed it).
# The copy's own papers (BRIEF, RULES, progress, scratch, pictures, built files) are not taken.
theirs=$(cd "$1" && pwd); base="$theirs.base"; mine=$(cd "${2:-$(dirname "$0")/../..}" && pwd)
[ -d "$base" ] || { echo "no base: $base"; exit 2; }
skip=(-not -path '*/target/*' -not -path './scratch/*' -not -path './pictures/*' -not -name BRIEF.md -not -name RULES.md -not -name progress.txt -not -name '*.ppm')
cd "$theirs" && find . -type f "${skip[@]}" | sort | while read -r f; do
  if [ ! -e "$base/$f" ]; then
    if [ ! -e "$mine/$f" ]; then mkdir -p "$(dirname "$mine/$f")"; cp "$f" "$mine/$f"; echo "new   $f"; else cmp -s "$f" "$mine/$f" || echo "BOTH-NEW $f"; fi
  elif ! cmp -s "$f" "$base/$f"; then
    if [ ! -e "$mine/$f" ]; then echo "CHANGED-BUT-GONE-IN-TREE $f"
    elif cmp -s "$mine/$f" "$base/$f"; then cp "$f" "$mine/$f"; echo "taken $f"
    else git merge-file "$mine/$f" "$base/$f" "$f" 2>/dev/null; echo "merged($?) $f"; fi
  fi
done
cd "$base" && find . -type f "${skip[@]}" | sort | while read -r f; do [ -e "$theirs/$f" ] || echo "GONE  $f (removed by the copy; remove it in the tree by hand if that is right)"; done
