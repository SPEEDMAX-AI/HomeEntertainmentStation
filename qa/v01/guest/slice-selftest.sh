#!/bin/bash
# v0.1 acceptance QA: build the delivered branches **on the target Linux machine** and run their
# own test suites. This is readiness evidence (does the slice compile and pass here), not
# acceptance - no acceptance item turns green because of it.
#
# Usage: slice-selftest.sh [ref ...]     # default: dev gpui-shell-v01 hes-data-layer
set -uo pipefail

REPO="${HES_QA_REPO:-https://github.com/SPEEDMAX-AI/HomeEntertainmentStation.git}"
ROOT="${HES_QA_SLICES:-$HOME/qa/v01/slices}"
REFS=("$@")
[ "${#REFS[@]}" -gt 0 ] || REFS=(dev gpui-shell-v01 hes-data-layer)

mkdir -p "$ROOT"
for ref in "${REFS[@]}"; do
  dir="$ROOT/$ref"
  rm -rf "$dir"
  echo "## ref=$ref"
  if ! git clone -q --depth 1 --branch "$ref" "$REPO" "$dir" 2>&1; then
    echo "## $ref: clone failed"
    continue
  fi
  echo "## $ref sha=$(git -C "$dir" rev-parse HEAD)"
  for ws in apps/hub apps/shell; do
    [ -f "$dir/$ws/Cargo.toml" ] || continue
    log="$ROOT/${ref//\//-}-$(basename "$ws").log"
    (cd "$dir/$ws" && cargo test --workspace 2>&1) > "$log"
    code=$?
    echo "### $ref $ws exit=$code log=$log"
    grep -E '^test result:|^error(\[|:)|^warning: unused|panicked at' "$log" | head -20 || true
    if [ "$code" -ne 0 ]; then
      echo "### last 25 lines of $log:"
      tail -n 25 "$log"
    fi
  done
done
