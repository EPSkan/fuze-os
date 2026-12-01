#!/bin/bash
# Every Lua file compiles. Hyprland drops into safe mode on a syntax error.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

require_luac() { command -v luac >/dev/null || fail "luac is required (brew install lua / pacman -S lua)"; }

mapfile -t files < <(repo_files '*.lua')
(( ${#files[@]} )) || { pass "lua: no files"; exit 0; }
require_luac
for file in "${files[@]}"; do
  [[ -f $ROOT/$file ]] || continue
  output=$(luac -p "$ROOT/$file" 2>&1) || fail "lua: $file" "$output"
done
pass "lua: ${#files[@]} files compile"
