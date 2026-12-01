-- Workspaces belong to a screen: Super+N is the Nth place of the focused screen, as the bar draws
-- its drops (shell/Island/workspaces.js, the same rule), never one of another screen. Workspace N
-- of a screen is id screen id x 10 + N, so a number never shifts when Hyprland drops an empty
-- workspace. A screen that was unplugged hands its workspaces to another, their ids outside
-- that screen's range: they follow its own places, by id, so Super+N still reaches them.
local tag_with = require("fuze.tags").tag_with
local M = {}
local RECONNECT_DELAY_MS = 1
local SCREEN_TAG = "fuze-screen:"

local function owner(window)
  local rest, tag = tag_with(window, SCREEN_TAG)
  local id, active, description = (rest or ""):match("^(%d+):([01]):(.*)$")
  if id then return tonumber(id), active == "1", description, tag end
end

function M.setup()
  local pending = false
  local known = {}
  local function reconcile()
    local monitors, counts, descriptions, connected = {}, {}, {}, {}
    for _, monitor in ipairs(hl.get_monitors()) do
      local description = monitor.description
      connected[monitor.name] = true
      if description and description ~= "" and not monitor.is_mirror then
        monitors[description] = monitor
        descriptions[monitor.name] = description
        counts[description] = (counts[description] or 0) + 1
      end
    end
    local returning, visible, occupied = {}, {}, {}
    for _, window in ipairs(hl.get_windows()) do
      if window.mapped and window.workspace.id > 0 then
        occupied[window.workspace.id] = true
        local id, active, description = owner(window)
        local target = description and monitors[description]
        if id == window.workspace.id and target and not known[target.name] and counts[description] == 1 and window.monitor.name ~= target.name then
          returning[id] = target.name
          if active then visible[id] = target.name end
        end
      end
    end
    for id, name in pairs(returning) do
      hl.dispatch(hl.dsp.workspace.move({ workspace = id, monitor = name }))
    end
    for id, name in pairs(visible) do
      local workspace = hl.get_workspace(id)
      if workspace and workspace.monitor and workspace.monitor.name == name then
        workspace.monitor:set_workspace({ workspace = id })
      end
    end
    -- Hyprland gives a screen plugged in the lowest free id, which can sit in another screen's
    -- range (2 when the first holds 1 and 3): the empty workspace it shows takes its own first
    -- free place. Renamed in place, as showing another would first need that one to exist.
    for _, monitor in ipairs(hl.get_monitors()) do
      local shown = monitor.active_workspace
      if not known[monitor.name] and not monitor.is_mirror and shown and shown.id > 0 and not occupied[shown.id] then
        local base = monitor.id * 10
        if shown.id <= base or shown.id > base + 9 then
          local id = base + 1
          while hl.get_workspace(id) do
            id = id + 1
          end
          hl.dispatch(hl.dsp.workspace.change_id({ workspace = shown.id, id = id }))
        end
      end
    end
    for _, window in ipairs(hl.get_windows()) do
      if window.mapped and window.workspace.id > 0 then
        local id, _, description, tag = owner(window)
        local monitor = window.monitor
        local current = descriptions[monitor.name]
        -- A migrated window keeps its first owner while that screen is absent.
        if id ~= window.workspace.id or not description or monitors[description] then
          local replacement
          if counts[current] == 1 then
            local active = monitor.active_workspace and monitor.active_workspace.id == window.workspace.id
            replacement = SCREEN_TAG .. window.workspace.id .. ":" .. (active and "1:" or "0:") .. current
          end
          if tag ~= replacement then
            if tag then hl.dispatch(hl.dsp.window.tag({ window = window, tag = "-" .. tag })) end
            if replacement then hl.dispatch(hl.dsp.window.tag({ window = window, tag = "+" .. replacement })) end
          end
        end
      end
    end
    known = connected
  end
  local function schedule()
    if pending or #hl.get_monitors() == 0 then return end
    pending = true
    hl.timer(function()
      pending = false
      reconcile()
    end, { timeout = RECONNECT_DELAY_MS, type = "oneshot" })
  end
  for _, event in ipairs({ "monitor.added", "monitor.removed", "workspace.active", "workspace.move_to_monitor",
    "window.open", "window.move_to_workspace", "hyprland.start", "config.reloaded" }) do
    hl.on(event, schedule)
  end
  schedule()
end

-- The id Super+`number` means on the focused screen.
local function target(number)
  local monitor = hl.get_active_monitor()
  if not monitor then
    return number
  end
  local base = monitor.id * 10
  local last, foreign, taken = 0, {}, {}
  for _, workspace in ipairs(hl.get_workspaces()) do
    local id = workspace.id
    if id > 0 then
      taken[id] = true
      if workspace.monitor and workspace.monitor.id == monitor.id then
        if id > base and id <= base + 9 then
          last = math.max(last, id - base)
        else
          table.insert(foreign, id)
        end
      end
    end
  end
  table.sort(foreign)
  if number > last and foreign[number - last] then
    return foreign[number - last]
  end
  local id = base + number
  -- Held by another screen (handed over to it): the first free id after this screen's last.
  if number > last and taken[id] then
    id = base + last + 1
    while taken[id] do
      id = id + 1
    end
  end
  return id
end

function M.focus(number)
  hl.dispatch(hl.dsp.focus({ workspace = target(number) }))
end

function M.move(number)
  hl.dispatch(hl.dsp.window.move({ workspace = target(number) }))
end

return M
