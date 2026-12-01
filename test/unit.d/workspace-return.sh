#!/bin/bash
# Screen identity restores workspaces across ports, without taking those of another screen.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools lua
lua - "$ROOT" <<'LUA'
package.path = arg[1] .. '/rootfs/usr/share/fuze/hypr/?.lua;' .. package.path
local module = dofile(arg[1] .. '/rootfs/usr/share/fuze/hypr/fuze/workspaces.lua')
local callbacks, timers, moved = {}, {}, {}
local function monitor(name, description)
  return { name = name, description = description, set_workspace = function(self, opts) self.active_workspace = { id = opts.workspace } end }
end
local panel, external = monitor('eDP-1', 'Panel'), monitor('HDMI-A-1', 'External serial 123')
local outputs = { panel, external }
local workspaces = { { id = 1, monitor = panel }, { id = 11, monitor = external }, { id = 12, monitor = external } }
external.active_workspace = workspaces[2]
local windows = {}
for _, workspace in ipairs(workspaces) do
  windows[#windows + 1] = setmetatable({ workspace = workspace, mapped = true, tags = {} }, {
    __index = function(window, key) if key == 'monitor' then return window.workspace.monitor end end,
  })
end
hl = {
  get_monitors = function() return outputs end,
  get_windows = function() return windows end,
  get_workspace = function(id) for _, ws in ipairs(workspaces) do if ws.id == id then return ws end end end,
  on = function(event, callback) callbacks[event] = callback end,
  timer = function(callback) timers[#timers + 1] = callback end,
  dsp = { workspace = { move = function(options) return options end }, window = { tag = function(options) return options end } },
  dispatch = function(opts)
    if opts.tag then
      local tags, value = opts.window.tags, opts.tag:sub(2)
      if opts.tag:sub(1, 1) == '+' then tags[#tags + 1] = value
      else for index, tag in ipairs(tags) do if tag == value then table.remove(tags, index); break end end end
      return
    end
    moved[#moved + 1] = opts
    for _, ws in ipairs(workspaces) do
      if ws.id == opts.workspace then
        for _, mon in ipairs(outputs) do if mon.name == opts.monitor then ws.monitor = mon end end
      end
    end
    callbacks['workspace.move_to_monitor']()
  end,
}
local function flush()
  local count = 0
  while #timers > 0 do
    count = count + 1
    assert(count < 20, 'workspace restoration must settle')
    table.remove(timers, 1)()
  end
end
module.setup()
flush()
assert(#moved == 0, 'initial connection must not move work')
outputs = { panel }
workspaces[2].monitor, workspaces[3].monitor = panel, panel
callbacks['monitor.removed']()
flush()
assert(#moved == 0, 'unplug must leave migration to Hyprland')
callbacks = {}
module.setup()
flush()
local replacement = monitor('DP-2', 'External serial 123')
outputs = { panel, replacement }
callbacks['monitor.added']()
flush()
assert(#moved == 2 and moved[1].monitor == 'DP-2' and moved[2].monitor == 'DP-2', 'all external workspaces must return on another port')
assert(workspaces[1].monitor == panel, 'internal work must not migrate')
assert(replacement.active_workspace.id == 11, 'previous visible workspace must be shown')
callbacks['monitor.added']()
flush()
assert(#moved == 2, 'repeated events must not move work again')
-- A new screen with a different identity must not take previous work.
outputs = { panel }
workspaces[2].monitor, workspaces[3].monitor = panel, panel
callbacks['monitor.removed']()
flush()
local other = monitor('DP-3', 'Other serial 456')
outputs = { panel, other }
callbacks['monitor.added']()
flush()
assert(#moved == 2, 'a different screen must not steal workspaces')
-- Workspaces inherited during disconnect do not become the backup screen's property.
outputs = {}
callbacks['monitor.removed']()
flush()
replacement = monitor('DP-6', 'External serial 123')
outputs = { replacement }
callbacks['monitor.added']()
flush()
assert(workspaces[1].monitor == panel, 'cascade must preserve the first disconnected owner')
assert(workspaces[2].monitor == replacement and workspaces[3].monitor == replacement)
-- A deliberate move to a connected screen must update ownership.
workspaces[2].monitor = replacement
outputs = { panel, replacement }
callbacks['monitor.added']()
flush()
local before_manual = #moved
workspaces[2].monitor = panel
callbacks['workspace.move_to_monitor']()
flush()
assert(#moved == before_manual and workspaces[2].monitor == panel, 'manual moves must not be undone')
-- An ambiguous identity must never select an arbitrary screen.
local twin = monitor('DP-4', replacement.description)
outputs = { replacement, twin }
callbacks['monitor.added']()
flush()
outputs = {}
callbacks['monitor.removed']()
flush()
local count = #moved
outputs = { monitor('DP-5', replacement.description) }
callbacks['monitor.added']()
flush()
assert(#moved == count, 'identical descriptions must use native connector behavior')
print('ok - workspace identity: port change, visibility, reload, cascade and duplicates')
LUA
