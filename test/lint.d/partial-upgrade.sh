#!/bin/bash
# Arch supports no partial upgrade: `pacman -Sy <packages>` refreshes the databases and upgrades
# only what it names, leaving a library newer than what links to it (mesa wanting a libLLVM that
# stayed behind). Refresh the databases only with -Syu.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

cd "$ROOT"
hits=$(repo_files . | grep -E '^(bin|cli|install|migrations|packaging|rootfs|settings|shell|tools)/' |
  xargs grep -nE 'pacman [^|;&]*-S[a-tv-z]*y[a-tv-z]*( |$)' 2>/dev/null) || true
[[ -z $hits ]] || fail "partial upgrade: pacman -Sy without -u" "$hits"
pass "partial upgrade: pacman refreshes its databases only with -Syu"
