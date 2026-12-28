#!/bin/bash
# only the tests whose name holds one of the words:   bash tools/work/tests.sh ribbon sketch_hand
# With no word: ALL tests of the app with the ignored ones (once, at the end of a work: about 15 minutes).
here=$(cd "$(dirname "$0")/../.." && pwd); cd "$here/crates/app" || exit 2
if [ $# -eq 0 ]; then bash "$here/tools/work/cargo.sh" test --profile work -- --include-ignored 2>&1 | grep -E "^test result|FAILED|panicked|failed" ; exit; fi
for w in "$@"; do echo "== $w"; bash "$here/tools/work/cargo.sh" test --profile work "$w" -- --include-ignored 2>&1 | grep -E "^test result|FAILED|panicked|failed|error(\[|:)"; done
