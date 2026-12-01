#!/bin/bash
# Files stay small enough to read whole: a file past its limit is split by what it does, or made
# shorter. The few already past it may shrink, never grow; adding one here is a decision for the maintainer.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

LIMIT=500
# A glue script past a page becomes a fuze subcommand (AGENTS.md).
SCRIPT_LIMIT=60
declare -A grown_past=(
  [settings/src/pages.rs]=1378
  [cli/src/appearance.rs]=941
  [cli/src/config.rs]=691
  [shell/Island/Bar.qml]=651
  [settings/src/window.rs]=598
  [settings/src/users.rs]=594
  [cli/src/main.rs]=555
  [cli/src/icon_font.rs]=534
  [cli/src/users.rs]=532
)

hits=""
while IFS= read -r file; do
  [[ -f $ROOT/$file ]] || continue
  lines=$(wc -l < "$ROOT/$file")
  limit=$LIMIT
  [[ $file == bin/* ]] && limit=$SCRIPT_LIMIT
  limit=${grown_past[$file]:-$limit}
  (( lines > limit )) && hits+="$file: $lines lines, limit $limit"$'\n'
done < <(repo_files '*.rs' '*.qml' '*.js' '*.lua' '*.swift' 'bin/*')

[[ -z $hits ]] || fail "file too long (split it by what it does, or shorten it)" "$hits"
pass "size: every file within its limit"
