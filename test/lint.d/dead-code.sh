#!/bin/bash
# Every function a shell .js module exports is used by the shell, not only by its tests: code
# written "for later" or left behind by a change goes in the same commit.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools node

cd "$ROOT"
hits=""
while IFS= read -r file; do
  for name in $(node -e "console.log(Object.keys(require('./$file')).join(' '))"); do
    # Called from a .qml or another module (`Model.mode(`), or by a sibling in its own file.
    elsewhere=$(repo_files 'shell/*.qml' 'shell/*.js' | xargs grep -l -E "\.$name([^A-Za-z0-9_]|$)" | grep -vx "$file" || true)
    inside=$(grep -cE "(^|[^A-Za-z0-9_.])$name\(" "$file" || true)
    [[ -z $elsewhere ]] && (( inside <= 1 )) && hits+="$file: $name"$'\n'
  done
done < <(repo_files 'shell/*.js')

[[ -z $hits ]] || fail "exported but used by nothing in the shell (delete it, and its test)" "$hits"
pass "dead code: every exported shell function is used"
