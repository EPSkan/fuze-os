#!/bin/bash
# The pad keys: Super+Q skips a pad freed into the tiling, and on a pad's window left and right walk
# the island's row, up and down do nothing, and moving sends the pad to the screen that way.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
if ! command -v lua >/dev/null; then in_build_machine "${BASH_SOURCE[0]}"; fi
need_tools lua
FUZE_PATH=$ROOT/rootfs/usr/share/fuze TEST=$ROOT/test lua - <<'LUA'
package.path = os.getenv("FUZE_PATH") .. "/hypr/?.lua;" .. os.getenv("TEST") .. "/?.lua;" .. package.path
local fake = require("fake-hyprland").new()
local monitor = { id = 0, width = 1920, height = 1080, scale = 1, active_workspace = { id = 1 } }
local window = { class = "be.fuze.keyone", tags = {}, monitor = monitor, workspace = { id = -1, name = "special:keyone" } }
fake.windows, fake.active, fake.shown = { window }, window, "special:keyone"
-- What reached Hyprland as a plain focus or move, outside the pads.
local function plain()
  local seen = {}
  for _, entry in ipairs(fake.log) do
    if type(entry.args) == "table" and entry.args.direction then seen[#seen + 1] = entry.kind .. " " .. entry.args.direction end
  end
  return seen
end
local pad = function(name) return { name = name, app = name, class = "be.fuze." .. name, installed = true } end
local api = require("fuze.pads").setup({ scratchpads = { pads = { pad("keyone"), pad("keytwo") } }, theme = { scratchpad = { size = 0.7 } } })

api.toggle("keyone")
api.float_or_detach()
assert(fake.shown == nil and window.workspace.id == 1, "the freed window must leave its pad, closed")
api.focus("left")
api.move("up")
assert(plain()[1] == "focus left" and plain()[2] == "move up", "a freed window must take the usual keys")
api.toggle_last()
assert(fake.shown == "special:keytwo", "Super+Q must open a pad the row shows, got " .. tostring(fake.shown))
api.toggle_last()
assert(fake.shown == nil, "Super+Q must close the open pad")

api.float_or_detach()
assert(fake.shown == "special:keyone", "the window sent back must show its pad")
api.focus("right")
assert(fake.shown == "special:keytwo", "right on a pad must show the next pad")
api.focus("up")
api.focus("down")
assert(fake.shown == "special:keytwo" and #plain() == 2, "up and down on a pad must do nothing")
api.focus("left")
assert(fake.shown == "special:keyone", "left on a pad must show the previous pad")
api.move("left")
assert(fake.shown == "special:keyone" and #plain() == 2 and not fake.focused_monitor, "with no screen that way, a pad must stay")
fake.neighbour = { name = "HDMI-A-1" }
api.move("right")
assert(fake.shown == "special:keyone" and fake.focused_monitor == "HDMI-A-1", "a pad must show on the screen beside")
assert(api.focused() == "keyone")
LUA
pass "pad keys: Super+Q skips a freed pad, left and right walk the pads, a pad moves to the screen beside"
