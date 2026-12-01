-- Keyboard and mouse shortcuts, all from the bindings settings (physical keys, see keys.lua).
local combo = require("fuze.keys").combo
local workspaces = require("fuze.workspaces")
local M = {}

local DIRECTIONS = { "up", "left", "down", "right" }

-- Hardware keys do the same thing everywhere: not settings. They work on the lock screen too.
local MEDIA_KEYS = {
  { "XF86AudioRaiseVolume", "wpctl set-volume -l 1 @DEFAULT_AUDIO_SINK@ 5%+", true },
  { "XF86AudioLowerVolume", "wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-", true },
  { "XF86AudioMute", "wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle", false },
  { "XF86AudioMicMute", "wpctl set-mute @DEFAULT_AUDIO_SOURCE@ toggle", false },
  -- The shell reads the new level back to show it (volume changes are watched directly).
  { "XF86MonBrightnessUp", "brightnessctl -e4 -n2 set 5%+ && fuze-shell ipc call osd brightness", true },
  { "XF86MonBrightnessDown", "brightnessctl -e4 -n2 set 5%- && fuze-shell ipc call osd brightness", true },
  { "XF86AudioPlay", "playerctl play-pause", false },
  { "XF86AudioPause", "playerctl play-pause", false },
  { "XF86AudioNext", "playerctl next", false },
  { "XF86AudioPrev", "playerctl previous", false },
}

-- ThinkPads send the print screen key as KEY_SELECTIVE_SCREENSHOT, which is past the keycodes XKB
-- can name: no keysym, only its code (634 + 8) reaches a bind.
local SELECTIVE_SCREENSHOT = "code:642"

function M.apply(settings, pads)
  local bindings = settings.bindings

  local function bind(name, action, options)
    local keys = bindings[name]
    if keys and keys ~= "" then
      hl.bind(combo(keys), action, options)
    end
  end

  local function launch(app)
    return hl.dsp.exec_cmd("uwsm app -- " .. app)
  end

  for _, direction in ipairs(DIRECTIONS) do
    bind("focus_" .. direction, function() pads.focus(direction) end)
    bind("move_" .. direction, function() pads.move(direction) end)
  end

  bind("close", hl.dsp.window.close())
  bind("fullscreen", hl.dsp.window.fullscreen())
  bind("float", pads.float_or_detach)
  bind("split", hl.dsp.layout("togglesplit"))
  bind("pin", hl.dsp.window.pin())
  bind("center", hl.dsp.window.center())
  bind("cycle", function()
    hl.dispatch(hl.dsp.window.cycle_next())
    hl.dispatch(hl.dsp.window.bring_to_top())
  end)

  local step = bindings.resize_step
  for name, delta in pairs({ wider = { step, 0 }, narrower = { -step, 0 }, taller = { 0, step }, shorter = { 0, -step } }) do
    bind(name, hl.dsp.window.resize({ x = delta[1], y = delta[2], relative = true }), { repeating = true })
  end

  -- On the focused screen's own workspaces (workspaces.lua): "m" counts only those.
  bind("workspace_next", hl.dsp.focus({ workspace = "m+1" }))
  bind("workspace_previous", hl.dsp.focus({ workspace = "m-1" }))

  bind("tabs", hl.dsp.group.toggle())
  bind("tab_next", hl.dsp.group.next())
  bind("tab_previous", hl.dsp.group.prev())

  bind("terminal", launch(settings.apps.terminal))
  -- Files opens a window, or summons its pad when the user made one.
  local files = settings.apps.files:gsub("%.desktop$", "")
  bind("files", function()
    if not pads.toggle_app(files) then
      hl.dispatch(hl.dsp.exec_cmd("uwsm app -- " .. settings.apps.files))
    end
  end)
  bind("launcher", hl.dsp.exec_cmd("fuze-shell ipc call launcher toggle"))
  bind("lock", hl.dsp.exec_cmd("fuze-shell ipc call lock lock"))
  for _, what in ipairs({ "area", "window", "screen" }) do
    bind("screenshot_" .. what, hl.dsp.exec_cmd("fuze-screenshot " .. what))
  end
  hl.bind(SELECTIVE_SCREENSHOT, hl.dsp.exec_cmd("fuze-screenshot area"))

  bind("pad_toggle", pads.toggle_last)
  for _, pad in ipairs(settings.scratchpads.pads) do
    if pad.key then
      hl.bind(combo(pad.key), function() pads.toggle(pad.name) end)
    end
  end

  local modifier = bindings.modifier
  for index = 1, 9 do
    -- A pad stays open over any workspace: the number alone always means a workspace.
    hl.bind(combo(modifier .. " + " .. index), function() workspaces.focus(index) end)
    -- A pad's window leaves its pad by the float shortcut only, which marks it freed.
    hl.bind(combo(modifier .. " + SHIFT + " .. index), function()
      if not pads.focused() then
        workspaces.move(index)
      end
    end)
  end
  for _, media in ipairs(MEDIA_KEYS) do
    hl.bind(media[1], hl.dsp.exec_cmd(media[2]), { locked = true, repeating = media[3] })
  end
  -- The monitor policy keeps a docked session usable and locks when its last external screen goes.
  hl.bind("switch:on:Lid Switch", function() fuze.monitors.lid(true) end, { locked = true })
  hl.bind("switch:off:Lid Switch", function() fuze.monitors.lid(false) end, { locked = true })

  -- Settings records a new shortcut while every shortcut is off (this submap has none of them).
  -- Escape brings them back, should Settings quit before it does.
  hl.define_submap("fuze-capture", function()
    hl.bind("Escape", hl.dsp.submap("reset"))
  end)

  hl.bind(modifier .. " + mouse:272", hl.dsp.window.drag(), { mouse = true })
  hl.bind(modifier .. " + mouse:273", hl.dsp.window.resize(), { mouse = true })
end

return M
