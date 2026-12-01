-- Scratchpads: apps kept off the workspaces and summoned centered over everything (ADR 0007).
-- Each pad is a special workspace. Interface, used by shortcuts and by the shell (`hyprctl eval`):
--   toggle(name)    show or hide one pad
--   toggle_last()   hide the open pad, or show the last one used
--   focused()       the name of the pad whose window has the focus, nil on any other window
--   focus(dir)      on a pad's window: left and right show the previous and next pad, up and down
--                   nothing; on any other window: move the focus that way
--   move(dir)       on a pad's window: show the pad on the next screen that way, if any; on any
--                   other window: move it that way
--   toggle_app(id)  show or hide the pad holding this app (desktop id); false when none does
--   float_or_detach()  on a pad window: move it into the tiling; on a detached pad window: send it
--                   back; on any other window: toggle floating. A browser's other windows are
--                   any other window: a browser pad holds one
--   preload()       start every pad's app, hidden in its pad (at login)
local tag_with = require("fuze.tags").tag_with
local PIP_TAG = require("fuze.pip").TAG
local M = {}
local AUTHENTICATION_TIMEOUT = 30
local LAUNCH_TIMEOUT = 30
-- The event comes in the middle of the move: act once it is over.
local AFTER_MOVE_MS = 1
-- `window.fullscreen` of a maximized window.
local MAXIMIZED = 1
-- On a window freed from its pad, followed by the pad's name. Tags live as long as the window,
-- through reloads; the island reads it to leave the pad out of its row.
local FREED_TAG = "fuze-freed:"

local function special(name)
  return "special:" .. name
end

-- A pad's class is the exact window class. Hyprland matches with a regex, so the class is
-- escaped and anchored there; Lua compares plain strings (a Lua pattern would read "-" as a
-- quantifier and never match "brave-browser").
local function class_rule(class)
  return "^(?i)" .. class:gsub("[%^%$%(%)%.%[%]%*%+%-%?%{%}|\\]", "\\%0") .. "$"
end

local function pad_name(workspace)
  local name = workspace and workspace.name
  return name and name:match("^special:(.+)$")
end

-- Monitors report width/height in physical pixels but positions in logical ones.
local function pad_size(monitor, ratio)
  return math.floor(monitor.width / monitor.scale * ratio), math.floor(monitor.height / monitor.scale * ratio)
end

function M.setup(settings)
  local pads = settings.scratchpads.pads
  local ratio = settings.theme.scratchpad.size
  local by_name = {}
  local state = { last = pads[1] and pads[1].name, monitor_of = {}, launched = {}, preloaded = {} }

  -- Order matters: moving after un-floating would float the window again.
  local function to_screen(window)
    hl.dispatch(hl.dsp.window.move({ window = window, workspace = window.monitor.active_workspace.id, follow = false }))
    hl.dispatch(hl.dsp.window.float({ window = window, action = "off" }))
  end

  local function fit(window, monitor, max_width, max_height)
    local width, height = pad_size(monitor, ratio)
    hl.dispatch(hl.dsp.window.resize({ window = window, exact = true,
      x = math.min(width, max_width or width), y = math.min(height, max_height or height) }))
    hl.dispatch(hl.dsp.window.center({ window = window }))
  end

  -- Hyprland refuses to center a tiled or fullscreen window. The size stays: only the place is the pad's.
  local function center(window)
    if window.floating and window.fullscreen == 0 then
      hl.dispatch(hl.dsp.window.center({ window = window }))
    end
  end

  -- `fuze config export` gives each pad the class its app declares and whether it is installed:
  -- the compositor reads no desktop entry.
  for _, pad in ipairs(pads) do
    by_name[pad.name] = pad
    hl.workspace_rule({ workspace = special(pad.name), on_created_empty = "uwsm app -- " .. pad.app .. ".desktop" })
    -- `silent` keeps a window the app reopens by itself from stealing focus.
    hl.window_rule({
      name = "fuze-pad-" .. pad.name,
      match = { class = class_rule(pad.class) },
      workspace = special(pad.name) .. " silent",
      float = true,
      size = { "monitor_w*" .. ratio, "monitor_h*" .. ratio },
      center = true,
    })
  end

  local function pad_of_class(class)
    for _, pad in ipairs(pads) do
      if class and class:lower() == pad.class:lower() then
        return pad
      end
    end
  end

  local api = {}
  local authentication, authentication_window

  function api.authentication(class, owner)
    local origin = hl.get_active_window()
    authentication = { class = class:lower(), expires = os.time() + AUTHENTICATION_TIMEOUT,
      workspace = origin and origin.monitor.active_workspace.id, owner = owner }
  end

  function api.finish_authentication(owner)
    if authentication and authentication.owner == owner then authentication = nil end
    if authentication_window and authentication_window.owner == owner then
      hl.dispatch(hl.dsp.window.close({ window = authentication_window.window }))
      authentication_window = nil
    end
  end

  -- A pad opens when it holds a window or can start its app. Spotify has no ARM build: its pad
  -- would open empty, the screen dimmed behind it.
  local function usable(pad)
    return #hl.get_workspace_windows(special(pad.name)) > 0 or pad.installed
  end

  -- Whether a window on the workspaces may go into this pad. A browser has many: only the one that
  -- left the pad goes back, and only while the pad is empty.
  local function takes(pad, window, attached)
    return not (by_name[pad.name] or {}).multi
      or #hl.get_workspace_windows(special(pad.name)) == 0
      and (attached or tag_with(window, FREED_TAG) == pad.name)
  end

  -- A window that has no place in a pad goes to the screen and shows: a pad steps aside for it.
  local function evict(window, name)
    to_screen(window)
    if pad_name(hl.get_active_special_workspace(window.monitor)) == name then
      hl.dispatch(hl.dsp.workspace.toggle_special(name))
    end
    hl.dispatch(hl.dsp.focus({ window = window }))
  end

  -- A pad's window that was freed into the tiling (float_or_detach): it lives on a workspace now.
  -- A browser has other windows on the workspaces: only the one freed from its pad counts.
  local function freed(pad)
    for _, window in ipairs(hl.get_windows()) do
      local class = window.class
      if class and class:lower() == pad.class:lower() and not pad_name(window.workspace)
          and (not pad.multi or tag_with(window, FREED_TAG) == pad.name) then
        return window
      end
    end
  end

  -- The island's pad row: a freed pad leaves it, so the keys that walk the row skip it.
  local function row()
    local out = {}
    for _, window in ipairs(hl.get_windows()) do
      local name = tag_with(window, FREED_TAG)
      if name then
        out[name] = true
      end
    end
    local listed = {}
    for _, pad in ipairs(pads) do
      if not out[pad.name] then
        listed[#listed + 1] = pad
      end
    end
    return listed
  end

  function api.toggle(name)
    local pad = by_name[name]
    if not pad or not usable(pad) then
      return
    end
    state.last = name
    -- Freed, the app is no longer summoned over everything: its shortcut takes you to it, until
    -- the same shortcut that freed it puts it back in its pad.
    local window = #hl.get_workspace_windows(special(name)) == 0 and freed(pad)
    if window then
      hl.dispatch(hl.dsp.focus({ window = window }))
      return
    end
    if #hl.get_workspace_windows(special(name)) == 0 then
      state.launched[name] = os.time() + LAUNCH_TIMEOUT
    end
    -- A drag leaves a pad anywhere, and Hyprland reports no drop: it comes back here, still hidden.
    if pad_name(hl.get_active_special_workspace()) ~= name then
      for _, held in ipairs(hl.get_workspace_windows(special(name))) do
        center(held)
      end
    end
    hl.dispatch(hl.dsp.workspace.toggle_special(name))
  end

  -- The open pad, else the last one used, else the first that can open, among the pads the
  -- island's row shows: on a machine without the first pad's app (Spotify on ARM), after a reload
  -- forgot the last one, or once the last one was freed into the tiling, the shortcut still opens
  -- a pad.
  function api.toggle_last()
    local open = pad_name(hl.get_active_special_workspace())
    if open and by_name[open] then
      return api.toggle(open)
    end
    local first
    for _, pad in ipairs(row()) do
      if usable(pad) then
        if pad.name == state.last then
          return api.toggle(pad.name)
        end
        first = first or pad.name
      end
    end
    if first then
      api.toggle(first)
    end
  end

  -- At login, every pad's app starts hidden in its pad: summoned later, it shows at once.
  function api.preload()
    for _, pad in ipairs(pads) do
      if #hl.get_workspace_windows(special(pad.name)) == 0 and not freed(pad) and pad.installed then
        state.launched[pad.name] = os.time() + LAUNCH_TIMEOUT
        state.preloaded[pad.name] = os.time() + LAUNCH_TIMEOUT
        hl.dispatch(hl.dsp.exec_cmd("uwsm app -- " .. pad.app .. ".desktop"))
      end
    end
  end
  hl.on("hyprland.start", api.preload)

  function api.toggle_app(app)
    for _, pad in ipairs(pads) do
      if pad.app == app then
        api.toggle(pad.name)
        return true
      end
    end
    return false
  end

  -- The pad `offset` places from the open one in the island's row, past those that cannot open.
  local function step(offset)
    local open = pad_name(hl.get_active_special_workspace())
    if not open then
      return api.toggle_last()
    end
    local listed = row()
    for index, pad in ipairs(listed) do
      if pad.name == open then
        for distance = 1, #listed - 1 do
          local candidate = listed[(index - 1 + distance * offset) % #listed + 1]
          if usable(candidate) then
            return api.toggle(candidate.name)
          end
        end
        return
      end
    end
  end

  -- The window holding the focus, not the open pad: with the focus on a window behind an open pad,
  -- the keys keep their usual meaning. A window freed into the tiling is no pad's any more.
  function api.focused()
    local window = hl.get_active_window()
    local name = window and pad_name(window.workspace)
    return by_name[name] and name or nil
  end

  -- A pad is alone on its workspace: there is no window beside it to focus, only other pads.
  function api.focus(direction)
    if not api.focused() then
      hl.dispatch(hl.dsp.focus({ direction = direction }))
    elseif direction == "left" then
      step(-1)
    elseif direction == "right" then
      step(1)
    end
  end

  -- A pad never moves within its screen: it shows on the screen beside, centered at its size by
  -- the `window.active` handler. Its workspace moves, never its window: Chromium closes every
  -- window it has when one is moved to another screen (docs/pitfalls.md).
  function api.move(direction)
    local name = api.focused()
    if not name then
      hl.dispatch(hl.dsp.window.move({ direction = direction }))
      return
    end
    local neighbour = hl.get_monitor(direction)
    if neighbour then
      hl.dispatch(hl.dsp.workspace.toggle_special(name))
      hl.dispatch(hl.dsp.focus({ monitor = neighbour.name }))
      api.toggle(name)
    end
  end

  function api.float_or_detach(selector, attached)
    local window
    if selector then
      window = hl.get_window(selector)
    else
      window = hl.get_active_window()
    end
    if not window then
      return
    end
    local in_pad = pad_name(window.workspace)
    local pad = attached and { name = attached } or pad_of_class(window.class)
    if in_pad and by_name[in_pad] then
      hl.dispatch(hl.dsp.window.tag({ window = window, tag = "+" .. FREED_TAG .. in_pad }))
      to_screen(window)
      -- The pad it left is empty now: close it, so the dimmed backdrop and the island's pad row
      -- go with it.
      local shown = pad_name(hl.get_active_special_workspace())
      if shown == in_pad and #hl.get_workspace_windows(special(in_pad)) == 0 then
        hl.dispatch(hl.dsp.workspace.toggle_special(in_pad))
      end
      hl.dispatch(hl.dsp.focus({ window = window }))
    elseif pad and takes(pad, window, attached) then
      hl.dispatch(hl.dsp.window.tag({ window = window, tag = "-" .. FREED_TAG .. pad.name }))
      local monitor = window.monitor
      hl.dispatch(hl.dsp.window.move({ window = window, workspace = special(pad.name), follow = false }))
      hl.dispatch(hl.dsp.window.float({ window = window, action = "on" }))
      fit(window, monitor)
      -- Back in its pad, the pad shows, with the island's pad row: the window does not vanish.
      if pad_name(hl.get_active_special_workspace()) ~= pad.name then
        hl.dispatch(hl.dsp.workspace.toggle_special(pad.name))
      end
      state.last = pad.name
    else
      hl.dispatch(hl.dsp.window.float({ action = "toggle" }))
    end
  end

  -- A pad holds its own app's window and nothing else. A window opened while a pad has the focus
  -- lands in it (Hyprland opens on the focused workspace): it goes to the screen's workspace,
  -- tiled. A browser pad keeps only the window it launched: a second one, or a link opened from
  -- another app while the pad is empty, goes there too.
  hl.on("window.open", function(window)
    if authentication and window and window.class and window.class:lower() == authentication.class then
      local pending = authentication
      authentication = nil
      if os.time() <= pending.expires then
        local monitor = window.monitor
        authentication_window = { window = "address:" .. window.address, owner = pending.owner }
        hl.dispatch(hl.dsp.window.move({ window = window, workspace = pending.workspace or monitor.active_workspace.id, follow = false }))
        hl.dispatch(hl.dsp.window.float({ window = window, action = "on" }))
        fit(window, monitor, settings.theme.accounts.authentication_width, settings.theme.accounts.authentication_height)
        local shown = hl.get_active_special_workspace(monitor)
        if shown then
          hl.dispatch(hl.dsp.workspace.toggle_special(shown.name:sub(9)))
        end
        hl.dispatch(hl.dsp.focus({ window = window }))
        return
      end
    end
    local name = window and pad_name(window.workspace)
    local pad = name and by_name[name]
    if not pad then
      return
    end
    -- A browser's picture-in-picture video stays on the screen, floating, pad open or not.
    if tag_with(window, PIP_TAG) then
      hl.dispatch(hl.dsp.window.move({ window = window, workspace = window.monitor.active_workspace.id, follow = false }))
      return
    end
    local mine = window.class and window.class:lower() == pad.class:lower()
    local launched = (state.launched[name] or 0) >= os.time() and #hl.get_workspace_windows(special(name)) == 1
    if mine and (not pad.multi or launched) then
      state.launched[name] = nil
      return
    end
    -- A window just opened is what one wants to see, the browser's own too (a sign-in page it
    -- pops up, a new window).
    evict(window, name)
  end)

  -- Whatever brought it (a shortcut, a drag, `hyprctl`, the user's Lua), a browser pad keeps one
  -- window: the one that was there.
  hl.on("window.move_to_workspace", function(window, workspace)
    local name = pad_name(workspace)
    local pad = name and by_name[name]
    if pad and pad.multi and #hl.get_workspace_windows(special(name)) > 1 then
      hl.timer(function() evict(window, name) end, { timeout = AFTER_MOVE_MS, type = "oneshot" })
    end
  end)

  -- An app asks to be shown (a link opened in the browser, through xdg-activation). Nothing else
  -- steals the focus (focus_on_activate is off), but a pad's app shows: in its pad, the pad opens;
  -- freed into the tiling, its window comes forward, as does the default browser's when no pad
  -- holds it. An app starting hidden at login may ask too: its pad stays closed.
  hl.on("window.urgent", function(window)
    local browser = settings.apps.browser_class
    local name = window and pad_name(window.workspace)
    if name and by_name[name] then
      if (state.preloaded[name] or 0) >= os.time() then
        return
      end
      if pad_name(hl.get_active_special_workspace()) ~= name then
        api.toggle(name)
      end
      hl.dispatch(hl.dsp.focus({ window = window }))
    elseif window and window.class and (pad_of_class(window.class)
        or browser and window.class:lower() == browser:lower()) then
      fuze.windows.activate("address:" .. window.address)
    end
  end)

  -- Window rules size a pad once, on the screen it opened on: resize it when it shows up elsewhere.
  -- Only on a screen change, re-centering on every focus fights the user.
  hl.on("window.active", function(window)
    local name = window and pad_name(window.workspace)
    if not (name and by_name[name]) or not window.floating then
      return
    end
    local monitor = window.monitor
    if state.monitor_of[name] == monitor.id then
      return
    end
    state.monitor_of[name] = monitor.id
    fit(window, monitor)
  end)

  -- Leaving fullscreen, Hyprland restores the last place recorded, a drag's included. Maximized, a
  -- pad would no longer float over the desktop, and Chromium asks for it by itself: a double click
  -- on the tabs, or at launch once it remembers it.
  hl.on("window.fullscreen", function(window)
    local name = window and pad_name(window.workspace)
    if not (name and by_name[name]) then
      return
    end
    if window.fullscreen == MAXIMIZED then
      hl.dispatch(hl.dsp.window.fullscreen({ window = window, mode = "maximized", action = "unset" }))
      fit(window, window.monitor)
    else
      center(window)
    end
  end)

  -- Windows left in the hidden workspace of a pad that no longer exists (renamed, removed) would
  -- stay out of reach: they go to the pad of their class, or back to the screen.
  local held = {}
  for _, window in ipairs(hl.get_windows()) do
    local name = pad_name(window.workspace)
    local pad = name and by_name[name]
    local stray = pad and not (window.class and window.class:lower() == pad.class:lower())
    local extra = pad and pad.multi and held[name]
    if pad then
      held[name] = true
    end
    if extra then
      to_screen(window)
    elseif stray then
      -- Another app's window caught in a pad before pads kept them out: back to the screen.
      to_screen(window)
    elseif name and name ~= "minimized" and not by_name[name] then
      local pad = pad_of_class(window.class)
      local destination = pad and special(pad.name) or window.monitor.active_workspace.id
      hl.dispatch(hl.dsp.window.move({ window = window, workspace = destination, follow = false }))
    end
  end

  return api
end

return M
