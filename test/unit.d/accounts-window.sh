#!/bin/bash
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
if ! command -v lua >/dev/null; then in_build_machine "${BASH_SOURCE[0]}"; fi
need_tools lua
FUZE_PATH=$ROOT/rootfs/usr/share/fuze TEST=$ROOT/test lua - <<'LUA'
package.path = os.getenv("FUZE_PATH") .. "/hypr/?.lua;" .. os.getenv("TEST") .. "/?.lua;" .. package.path
local Fake = require("fake-hyprland")
local fake = Fake.new()
local monitor = { width = 1920, height = 1080, scale = 1, active_workspace = { id = 7 } }
fake.active, fake.shown = { monitor = monitor }, "special:brave"
local api = require("fuze.pads").setup({ scratchpads = { pads = {} }, theme = { scratchpad = { size = 0.7 }, accounts = { authentication_width = 720, authentication_height = 760 } } })
local open = fake.handlers["window.open"]
api.authentication("Brave-browser", "first")
local unrelated = { class = "Terminal", workspace = { name = "7" } }
open(unrelated)
assert(unrelated.floating == nil)
local window = { class = "brave-BROWSER", address = "0x42", monitor = monitor, workspace = { name = "special:brave" } }
open(window)
assert(window.workspace.id == 7 and window.floating and window.centered and fake.focused == window)
assert(window.size[1] == 720 and window.size[2] == 756 and fake.shown == nil)
api.finish_authentication("other")
assert(#Fake.only(fake, "close") == 0)
api.finish_authentication("first")
api.finish_authentication("first")
local closed = Fake.only(fake, "close")
assert(#closed == 1 and closed[1].window == "address:0x42")
api.authentication("brave-browser", "second")
api.finish_authentication("second")
local later = { class = "brave-browser", workspace = { name = "7" } }
open(later)
assert(later.floating == nil)
LUA
pass "authentication window: leaves scratchpads, floats on the origin workspace, closes only its own window"
