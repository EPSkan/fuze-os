#!/bin/bash
# A picture-in-picture video from a browser kept in a pad stays on the screen, floating, unfocused.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
if ! command -v lua >/dev/null; then in_build_machine "${BASH_SOURCE[0]}"; fi
need_tools lua
FUZE_PATH=$ROOT/rootfs/usr/share/fuze TEST=$ROOT/test lua - <<'LUA'
package.path = os.getenv("FUZE_PATH") .. "/hypr/?.lua;" .. os.getenv("TEST") .. "/?.lua;" .. package.path
local Fake = require("fake-hyprland")
local fake = Fake.new()
local settings = { scratchpads = { pads = { { name = "brave", app = "brave-browser", class = "brave-browser", installed = true, multi = true } } },
  theme = { scratchpad = { size = 0.7 }, pip = { width = 0.25 }, window = { gap_outer = 12 }, island = { height = 34 } } }
require("fuze.pip").apply(settings)
local pip = fake.rules["fuze-pip"]
assert(pip.float and pip.pin and pip.no_initial_focus and pip.no_follow_mouse, "a picture-in-picture video must float on every workspace, unfocused")
require("fuze.pads").setup(settings)
local video = { class = "brave-browser", title = "Picture in picture", tags = { "fuze-pip" }, monitor = { active_workspace = { id = 4 } }, workspace = { id = -1, name = "special:brave" } }
fake.handlers["window.open"](video)
assert(#fake.log == 1 and fake.log[1].kind == "move" and video.workspace.id == 4, "the video must leave the pad for the screen's workspace, and nothing else")
LUA
pass "pip: floats on every workspace, never focused, out of a browser's pad"
