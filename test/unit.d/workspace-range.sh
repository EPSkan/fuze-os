#!/bin/bash
# A screen plugged in shows its own first workspace, never a free id in another screen's range.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools lua
lua - "$ROOT" <<'LUA'
package.path = arg[1] .. '/rootfs/usr/share/fuze/hypr/?.lua;' .. package.path
local module = dofile(arg[1] .. '/rootfs/usr/share/fuze/hypr/fuze/workspaces.lua')
local callbacks, timers, workspaces = {}, {}, {}
local function workspace(id, monitor)
  workspaces[id] = { id = id, name = tostring(id), monitor = monitor }
  return workspaces[id]
end
local function monitor(id, name)
  return { id = id, name = name, description = name }
end
local panel = monitor(0, 'Panel')
local outputs = { panel }
panel.active_workspace = workspace(1, panel)
local windows = { { workspace = workspace(3, panel), monitor = panel, mapped = true, tags = {} } }
hl = {
  get_monitors = function() return outputs end,
  get_windows = function() return windows end,
  get_workspace = function(id) return workspaces[id] end,
  on = function(event, callback) callbacks[event] = callback end,
  timer = function(callback) timers[#timers + 1] = callback end,
  dsp = {
    window = { tag = function(options) return options end },
    workspace = { change_id = function(options) options.change_id = true; return options end },
  },
  dispatch = function(options)
    if not options.change_id then return end
    local renamed = assert(workspaces[options.workspace], 'no workspace ' .. options.workspace)
    assert(not workspaces[options.id], 'id ' .. options.id .. ' is taken')
    workspaces[options.workspace], workspaces[options.id] = nil, renamed
    renamed.id = options.id
  end,
}
local function flush()
  while #timers > 0 do table.remove(timers, 1)() end
end
module.setup()
flush()
-- Hyprland gives a new screen the lowest free id: 2, in the first screen's range (1 to 9).
local external = monitor(1, 'External')
external.active_workspace = workspace(2, external)
outputs = { panel, external }
callbacks['monitor.added']()
flush()
assert(external.active_workspace.id == 11, 'a new screen must show its own first workspace, got ' .. external.active_workspace.id)
assert(panel.active_workspace.id == 1, 'the first screen must keep its workspace')
-- Known since, the screen keeps a workspace one moves to by hand.
external.active_workspace = workspace(4, external)
callbacks['workspace.active']()
flush()
assert(external.active_workspace.id == 4, 'a known screen must keep the workspace it shows')
print('ok - workspace range: a new screen starts in its own range')
LUA
