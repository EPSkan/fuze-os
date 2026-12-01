#!/bin/bash
# The lid switch wins over a stale hardware read; hotplug always leaves a usable screen.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools lua

scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
printf '#!/bin/bash\necho eDP-1\n' > "$scratch/fuze-hw-internal-display"
cat > "$scratch/fuze-hw-lid-closed" <<'SH'
#!/bin/bash
[[ $(<"$FUZE_TEST_LID_FILE") == closed ]]
SH
export FUZE_TEST_LID_FILE=$scratch/lid
echo open > "$FUZE_TEST_LID_FILE"
cat > "$scratch/fuze" <<'SH'
#!/bin/bash
[[ $1 == displays && $2 == density ]]
if [[ ${5:-} == --laptop ]]; then echo 1.25; else echo 1; fi
SH
chmod +x "$scratch"/*
PATH=$scratch:$PATH lua - "$ROOT" <<'LUA'
local monitors = dofile(arg[1] .. "/rootfs/usr/share/fuze/hypr/fuze/monitors.lua")
local outputs, events, timers, calls, locks, focused, populated, focus
local function flush()
  local count = 0
  while #timers > 0 do
    count = count + 1
    assert(count < 20, "monitor changes must settle, not recurse")
    table.remove(timers, 1)()
  end
end
local function event(name)
  if events[name] then events[name]() end
end
local function setup(rules, docked)
  outputs = {
    { name = "eDP-1", description = "Laptop", full_description = "Laptop panel", x = 0, y = 0, width = 1920, height = 1200, physical_width = 300, physical_height = 190, refresh_rate = 60, transform = 0, scale = 1, connected = true, enabled = true },
    { name = "DP-1", x = 3000, y = 0, width = 2560, height = 1440, physical_width = 600, physical_height = 340, refresh_rate = 60, transform = 0, scale = 1, connected = docked or false, enabled = true },
  }
  events, timers, calls, locks, focused = {}, {}, {}, 0, nil
  populated, focus = true, outputs[1]
  hl = {
    get_active_monitor = function() return focus end,
    get_workspace_windows = function() return populated and { {} } or {} end,
    get_workspace = function()
      return { monitor = { set_workspace = function(_, options) focused = options.workspace end } }
    end,
    dsp = { exec_cmd = function(command) return command end },
    dispatch = function(command)
      assert(command == "fuze-shell ipc call lock lock")
      locks = locks + 1
    end,
    on = function(name, callback) events[name] = callback end,
    timer = function(callback) table.insert(timers, callback) end,
    get_monitor = function(selector)
      for _, output in ipairs(outputs) do
        if selector == output.name or selector == "desc:" .. (output.full_description or "") then return output end
      end
    end,
    get_monitors = function()
      local active = {}
      for _, output in ipairs(outputs) do
        if output.connected and output.enabled then table.insert(active, output) end
      end
      return active
    end,
    monitor = function(rule)
      table.insert(calls, rule)
      for _, output in ipairs(outputs) do
        if rule.output == output.name or rule.output == "desc:" .. (output.full_description or "") then
          output.enabled = not rule.disabled
          if type(rule.scale) == "number" then output.scale = rule.scale end
          local x, y = tostring(rule.position):match("^(%-?%d+)x(%-?%d+)$")
          if x then
            output.x, output.y = tonumber(x), tonumber(y)
          elseif rule.position == "auto-right" then
            output.x = 5000
          end
          event(rule.disabled and "monitor.removed" or "monitor.added")
        end
      end
    end,
  }
  local api = monitors.apply({ displays = { monitors = rules or {} } })
  event("hyprland.start")
  flush()
  return api
end

local saved = { description = "Laptop panel", mode = "1280x800@60", scale = 1.5, position = "0x300", rotation = 90 }
local api = setup({ saved })
assert(outputs[1].scale == saved.scale, "density must not override a saved description rule")
api.lid(true)
flush()
assert(outputs[1].enabled, "closing without another screen must keep the panel")
assert(locks == 1, "closing without another screen must lock")
outputs[2].connected = true
event("monitor.added")
flush()
assert(not outputs[1].enabled, "connecting while closed must turn the panel off")
assert(locks == 1, "connecting must not unlock an already locked session")
local count = #calls
event("monitor.added")
event("monitor.layout_changed")
flush()
assert(#calls == count, "a stable layout must not reapply monitor rules")
outputs[2].connected = false
event("monitor.removed")
flush()
assert(outputs[1].enabled, "unplugging the last external screen must restore the panel")
assert(locks == 2, "unplugging the last external screen while closed must lock")
local restored = calls[#calls]
assert(restored.mode == saved.mode and restored.scale == saved.scale)
assert(restored.position == saved.position and restored.transform == 1)
outputs[2].connected = true
event("monitor.added")
flush()
assert(not outputs[1].enabled)
api.lid(false)
flush()
assert(outputs[1].enabled, "opening must restore the configured panel")

local function hardware_lid(value)
  local file = assert(io.open(os.getenv("FUZE_TEST_LID_FILE"), "w"))
  file:write(value)
  file:close()
end
hardware_lid("closed")
api = setup({ saved }, true)
assert(not outputs[1].enabled, "starting docked with a closed lid must use the external screen")
hardware_lid("open")
outputs[2].width = 0
event("monitor.layout_changed")
flush()
assert(outputs[1].enabled, "losing the external mode must restore the panel")
outputs[2].width = 2560
event("monitor.layout_changed")
flush()
assert(not outputs[1].enabled, "a stale hardware read must not override the remembered switch state")
hardware_lid("closed")
api.lid(false)
flush()
assert(outputs[1].enabled, "opening must win over a stale closed hardware read")
hardware_lid("open")

api = setup({}, true)
outputs[1].active_workspace = { id = 7, name = "7" }
api.lid(true)
flush()
assert(locks == 0, "closing with an external screen must keep the session usable")
assert(focused == 7, "the panel's visible workspace must stay visible after closing")
outputs[2].connected = false
event("monitor.removed")
flush()
assert(locks == 1, "losing the last external screen while closed must lock")
event("monitor.layout_changed")
flush()
assert(locks == 1, "a stable closed layout must not lock repeatedly")

api = setup({}, true)
outputs[1].active_workspace = { id = 7, name = "7" }
populated, focused = false, 8
api.lid(true)
flush()
assert(focused == 8, "an empty panel workspace must not hide work on the external screen")

api = setup({}, true)
outputs[1].active_workspace = { id = 7, name = "7" }
focus, focused = outputs[2], 2
api.lid(true)
flush()
assert(focused == 2, "closing while working on the external screen must keep its workspace visible")

for _, unusable in ipairs({ { width = 0 }, { height = 0 }, { is_mirror = true }, { name = "FALLBACK" } }) do
  api = setup()
  outputs[2].connected = true
  for field, value in pairs(unusable) do outputs[2][field] = value end
  api.lid(true)
  flush()
  assert(outputs[1].enabled, "an unusable output cannot replace the panel")
end

api = setup({ { name = "eDP-1", enabled = false } })
outputs[2].connected = true
api.lid(true)
flush()
api.lid(false)
flush()
assert(not outputs[1].enabled, "opening must not undo a manual disable")

api = setup()
assert(outputs[1].scale == 1.25, "an unconfigured laptop must use its density")
outputs[2].scale = 2
outputs[2].connected = true
event("monitor.added")
flush()
assert(outputs[2].scale == 1, "a newly connected unconfigured screen must use its density")
count = #calls
event("monitor.layout_changed")
flush()
assert(#calls == count, "density and lid reconciliation must settle together")

api = setup({ { description = "Laptop panel", position = "0x300", rotation = 90 } })
assert(outputs[1].scale == 1.25, "a position or rotation alone must not disable automatic scaling")
outputs[1].width, outputs[1].height = 2560, 1600
outputs[1].refresh_rate, outputs[1].transform, outputs[1].scale = 30, 1, 2
event("monitor.layout_changed")
flush()
local fitted = calls[#calls]
assert(fitted.mode == "2560x1600@30.000000", "automatic scaling must preserve the active mode")
assert(fitted.position == "0x300" and fitted.transform == 1, "automatic scaling must preserve placement and rotation")

api = setup()
local host = { { name = "eDP-1", mode = "3840x2400@30", scale = 2, position = "0x0" } }
api.host(host)
flush()
assert(outputs[1].scale == 2, "the Mac's pixel-per-point scale must win over guessed density")
count = #calls
event("monitor.layout_changed")
event("monitor.removed")
flush()
assert(#calls == count, "the Mac scale and automatic scaling must settle together")
outputs[1].width, outputs[1].height, outputs[1].scale, outputs[1].transform = 6016, 3384, 1, 1
event("monitor.layout_changed")
flush()
fitted = calls[#calls]
assert(fitted.mode == host[1].mode and fitted.transform == 0,
  "a stale monitor snapshot must not replace the Mac's pending mode or rotation")
api.host({})
flush()
assert(outputs[1].scale == 1.25, "released host outputs must regain automatic density")

api = setup({ saved })
api.host(host)
flush()
assert(outputs[1].scale == saved.scale, "the Mac must not override an explicit user scale")
local applied = calls[#calls]
assert(applied.mode == saved.mode and applied.position == saved.position and applied.transform == 1)
outputs[1].name = "eDP-2"
host[1].name = "eDP-2"
api.host(host)
flush()
assert(outputs[1].scale == saved.scale, "the user scale must follow a described screen to another port")

api = setup({
  { description = "Laptop panel", position = "0x0", scale = 1.5 },
  { description = "External", position = "0x0", scale = 1, cm = "hdr", white = 450 },
}, true)
outputs[2].description, outputs[2].full_description = "External", "External"
outputs[2].x = 0
event("monitor.layout_changed")
flush()
assert(outputs[1].x == 0 and outputs[2].x == 5000, "two screens must never share a place")
local moved = calls[#calls]
assert(moved.output == "DP-1" and moved.scale == 1 and moved.mode == "2560x1440@60.000000" and moved.transform == 0
  and moved.cm == "hdr" and moved.bitdepth == 10 and moved.sdr_max_luminance == 450,
  "stepping aside must keep what the screen shows")
count = #calls
event("monitor.layout_changed")
flush()
assert(#calls == count, "separated screens must settle")

api = setup({}, true)
outputs[2].x = 1535
event("monitor.layout_changed")
flush()
assert(outputs[2].x == 5000, "a single logical pixel in common is an overlap")
api = setup({}, true)
outputs[1].transform, outputs[2].x = 1, 1000
event("monitor.layout_changed")
flush()
assert(outputs[2].x == 1000, "a rotated screen takes its height across")
api = setup({}, true)
outputs[2].x, outputs[2].is_mirror = 0, true
event("monitor.layout_changed")
flush()
assert(outputs[2].x == 0, "a mirror shares its source's place on purpose")
LUA
pass "monitors: lid events, hotplug, last screen, saved geometry and unusable outputs"
