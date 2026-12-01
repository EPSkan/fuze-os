#!/bin/bash
# A pad's app asking to be shown (a link opened in the browser) opens its pad, or brings its freed
# window forward, as does the default browser held by no pad; other apps never take the focus, nor
# an app starting hidden at login.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
if ! command -v lua >/dev/null; then in_build_machine "${BASH_SOURCE[0]}"; fi
need_tools lua
FUZE_PATH=$ROOT/rootfs/usr/share/fuze TEST=$ROOT/test lua - <<'LUA'
package.path = os.getenv("FUZE_PATH") .. "/hypr/?.lua;" .. os.getenv("TEST") .. "/?.lua;" .. package.path
local Fake = require("fake-hyprland")
local fake = Fake.new()
local browser = { class = "brave-browser", address = "0x1", tags = {}, workspace = { id = -1, name = "special:brave" } }
fake.windows = { browser }
local activated
fuze = { windows = { activate = function(selector) activated = selector end } }
local api = require("fuze.pads").setup({ scratchpads = { pads = {
  { name = "brave", app = "brave-browser", class = "brave-browser", installed = true, multi = true },
} }, apps = { browser_class = "firefox" }, theme = { scratchpad = { size = 0.7 } } })
local urgent = fake.handlers["window.urgent"]

urgent(browser)
assert(fake.shown == "special:brave" and fake.focused == browser, "a pad's app asking to be shown must open its pad")
urgent(browser)
assert(fake.shown == "special:brave", "an open pad must stay open")
fake.shown = nil
browser.workspace = { id = 3, name = "3" }
urgent(browser)
assert(fake.shown == nil and activated == "address:0x1", "a freed pad window must come forward where it is")
activated = nil
urgent({ class = "Slack", address = "0x2", tags = {}, workspace = { id = 2, name = "2" } })
assert(activated == nil and fake.shown == nil, "another app must not take the focus")
urgent({ class = "Firefox", address = "0x3", tags = {}, workspace = { id = 2, name = "2" } })
assert(activated == "address:0x3" and fake.shown == nil, "the default browser held by no pad must come forward")
api.preload()
browser.workspace = { id = -1, name = "special:brave" }
urgent(browser)
assert(fake.shown == nil, "an app starting hidden at login must leave its pad closed")
LUA
pass "pad activation: a pad's app and the default browser show when they ask, other apps and hidden starts do not"
