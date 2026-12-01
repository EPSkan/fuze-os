#!/bin/bash
# The Mac launcher builds and its tests pass. Mac only: it is an AppKit app.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

[[ $(uname -s) == Darwin ]] || { skip "mac: not a Mac"; exit 0; }
need_tools swift pkg-config
pkg-config --exists gio-unix-2.0 || { skip "mac: needs glib (brew install glib)"; exit 0; }
output=$(cd "$ROOT/mac" && swift build -q 2>&1 && swift test -q 2>&1) || fail "mac" "$output"
pass "mac: launcher builds, $(grep -c '^@Test' "$ROOT"/mac/Tests/*/*.swift | awk -F: '{ n += $2 } END { print n }') tests"
