#!/bin/bash
# A short press on the power key sleeps only with the screens on, and never just after waking.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
if ! command -v lua >/dev/null; then in_build_machine "${BASH_SOURCE[0]}"; fi
need_tools lua
FUZE_PATH=$ROOT/rootfs/usr/share/fuze lua - <<'LUA'
package.path = os.getenv("FUZE_PATH") .. "/hypr/?.lua;" .. package.path
local power = require("fuze.power")
assert(power.sleeps(1000, 1000, 0, true), "screens on, awake for long: the press sleeps")
assert(not power.sleeps(1000, 1000, 0, false), "screens off: the press only wakes them")
assert(not power.sleeps(1000, 400, 0, true), "the clock not read since before a sleep: just woken")
assert(not power.sleeps(1000, 1000, 998, true), "just woken: the press only wakes the screens")
assert(power.sleeps(1010, 1010, 998, true), "a while after waking, the press sleeps again")
LUA
pass "power key: sleeps with the screens on, never just after waking"
