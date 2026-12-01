#!/bin/bash
# A pad stays centered: leaving fullscreen, and whenever it opens, whatever moved it meanwhile.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
if ! command -v lua >/dev/null; then in_build_machine "${BASH_SOURCE[0]}"; fi
need_tools lua
FUZE_PATH=$ROOT/rootfs/usr/share/fuze TEST=$ROOT/test lua - <<'LUA'
package.path = os.getenv("FUZE_PATH") .. "/hypr/?.lua;" .. os.getenv("TEST") .. "/?.lua;" .. package.path
local Fake = require("fake-hyprland")
local fake = Fake.new()
local window = { class = "be.fuze.one", address = "0x1", tags = {}, floating = true, fullscreen = 0,
  workspace = { id = -1, name = "special:one" } }
fake.windows = { window }
local api = require("fuze.pads").setup({ scratchpads = { pads = {
  { name = "one", app = "one", class = "be.fuze.one", installed = true },
} }, theme = { scratchpad = { size = 0.7 } } })
local changed = fake.handlers["window.fullscreen"]
local function centered() return #Fake.only(fake, "center") end

window.fullscreen = 2
changed(window)
assert(centered() == 0, "a pad going fullscreen must not be centered")
window.fullscreen = 0
changed(window)
assert(centered() == 1, "a pad leaving fullscreen must be centered")
changed({ class = "other", address = "0x2", tags = {}, floating = true, fullscreen = 0, workspace = { id = 1, name = "1" } })
assert(centered() == 1, "a window outside the pads must stay where it is")

api.toggle("one")
assert(fake.shown == "special:one" and centered() == 2, "a pad must open centered")
api.toggle("one")
assert(fake.shown == nil and centered() == 2, "a closing pad must not move")
window.fullscreen = 2
api.toggle("one")
assert(centered() == 2, "a fullscreen pad must open as it is")

local function dispatched(kind) return #Fake.only(fake, kind) end
local resized, unset = dispatched("resize"), dispatched("fullscreen")
window.fullscreen = 1
window.monitor = { width = 1920, height = 1200, scale = 1 }
changed(window)
assert(dispatched("fullscreen") == unset + 1, "a maximized pad must leave that state")
assert(dispatched("resize") == resized + 1, "a pad leaving maximized must take its size again")
LUA
pass "pad centered: a pad comes back to the center leaving fullscreen and each time it opens, and is never maximized"
