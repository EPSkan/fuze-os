#!/bin/bash
# Every shader the shell loads is compiled (*.frag.qsb, committed next to its source) from the
# source as it is now: Quickshell only reads the compiled file.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

qsb=/usr/lib/qt6/bin/qsb
if [[ ! -x $qsb ]]; then
  in_build_machine "${BASH_SOURCE[0]}"
fi

count=0
tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
while IFS= read -r file; do
  file=${file#"$ROOT"/}
  "$qsb" --glsl '100es,120,150' --hlsl 50 --msl 12 -o "$tmp" "$ROOT/$file" || fail "shaders: $file does not compile"
  cmp -s "$tmp" "$ROOT/$file.qsb" || fail "shaders: $file.qsb is stale, run: $qsb --glsl '100es,120,150' --hlsl 50 --msl 12 -o $file.qsb $file"
  count=$((count + 1))
done < <(find "$ROOT/shell" -name '*.frag' | sort)
pass "shaders: $count compiled and current"
