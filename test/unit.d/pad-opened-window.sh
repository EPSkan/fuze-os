#!/bin/bash
# A browser pad holds one window. A window the browser kept in a pad opens (a sign-in page, a new
# window) shows on the screen, the open pad steps aside for it, and no other way into the pad
# leaves two windows in it.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
if ! command -v lua >/dev/null; then in_build_machine "${BASH_SOURCE[0]}"; fi
need_tools lua
FUZE_PATH=$ROOT/rootfs/usr/share/fuze TEST=$ROOT/test lua - <<'LUA'
package.path = os.getenv("FUZE_PATH") .. "/hypr/?.lua;" .. os.getenv("TEST") .. "/?.lua;" .. package.path
local Fake = require("fake-hyprland")
local fake = Fake.new()
local monitor = { active_workspace = { id = 4 }, width = 1920, height = 1080, scale = 1 }
local launched = { class = "brave-browser", tags = {}, monitor = monitor, workspace = { id = -1, name = "special:brave" } }
local popup = { class = "brave-browser", tags = {}, monitor = monitor, workspace = { id = -1, name = "special:brave" } }
require("fuze.pads").setup({ scratchpads = { pads = {
  { name = "brave", app = "brave-browser", class = "brave-browser", installed = true, multi = true },
} }, theme = { scratchpad = { size = 0.7 } } })
fake.windows, fake.shown = { launched, popup }, "special:brave"
fake.handlers["window.open"](popup)
assert(popup.workspace.id == 4, "the browser's new window must go to the screen")
assert(fake.shown == nil and fake.focused == popup, "the open pad must step aside for it")

local settings = { scratchpads = { pads = {
  { name = "brave", app = "brave-browser", class = "brave-browser", installed = true, multi = true },
  { name = "chat", app = "chat", class = "chat", installed = true },
} }, theme = { scratchpad = { size = 0.7 } } }
local function window(class, workspace, tags)
  return { class = class, tags = tags or {}, monitor = monitor, workspace = { id = -1, name = workspace } }
end
local function setup(...)
  fake = Fake.new()
  fake.windows = { ... }
  return require("fuze.pads").setup(settings)
end
local function moved_in(window, name)
  hl.timer = function(callback) callback() end
  window.workspace = { id = -1, name = name }
  fake.handlers["window.move_to_workspace"](window, window.workspace)
end

local in_pad, tiled = window("brave-browser", "special:brave"), window("brave-browser", "4")
local pads = setup(in_pad, tiled)
fake.active = tiled
pads.float_or_detach()
assert(tiled.workspace.name == "4", "the float key must not put a second window in a browser pad")
assert(in_pad.workspace.name == "special:brave")
assert(#Fake.only(fake, "float") == 1 and Fake.only(fake, "float")[1].action == "toggle", "it floats it instead")

local other = window("brave-browser", "4")
pads = setup(other)
fake.active = other
pads.float_or_detach()
assert(other.workspace.name == "4", "a browser window the pad never held stays out of an empty pad")

local freed = window("brave-browser", "4", { "fuze-freed:brave" })
pads = setup(freed)
fake.active = freed
pads.float_or_detach()
assert(freed.workspace.name == "special:brave", "the window that left the pad goes back")

local home, again = window("brave-browser", "special:brave"), window("brave-browser", "4", { "fuze-freed:brave" })
pads = setup(home, again)
fake.active = again
pads.float_or_detach()
assert(again.workspace.name == "4", "the freed window waits while the pad holds another")

local kept, dragged = window("brave-browser", "special:brave"), window("brave-browser", "4")
setup(kept, dragged)
fake.shown = "special:brave"
moved_in(dragged, "special:brave")
assert(dragged.workspace.id == 4 and kept.workspace.name == "special:brave", "any other way in is undone")
assert(fake.shown == nil and fake.focused == dragged, "and the window shows")
assert(not dragged.floating, "tiled it came, tiled it leaves")

local floating = window("brave-browser", "4")
floating.floating, floating.tags = true, { "fuze-freed:brave" }
local back = setup(floating)
fake.active = floating
back.float_or_detach()
assert(floating.workspace.name == "special:brave" and floating.floating, "a floating window stays floating back in its pad")

local alone = window("brave-browser", "4")
setup(alone)
moved_in(alone, "special:brave")
assert(alone.workspace.name == "special:brave", "an empty pad takes a window moved in")

local first, second = window("brave-browser", "special:brave"), window("brave-browser", "special:brave")
setup(first, second)
assert(first.workspace.name == "special:brave" and second.workspace.id == 4, "a reload undoes two windows in a pad")

local dialog, main = window("chat", "special:chat"), window("chat", "special:chat")
setup(dialog, main)
moved_in(main, "special:chat")
assert(main.workspace.name == "special:chat", "an app that is no browser keeps its windows together")
LUA
pass "pad opened window: a browser pad holds one window, whatever tries to add one"
