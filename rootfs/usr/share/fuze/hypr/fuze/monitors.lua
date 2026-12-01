-- Screens: one rule per screen stored by the Displays page (`displays.monitors`), named by
-- description so a cable moved to another port keeps its settings (a virtual screen without one
-- goes by connector name). A rule without a position lines up to the right; any screen without a
-- rule gets its preferred mode and the scale of its density (`fuze displays density`), so the
-- desktop has the same size on any screen; worked out again whenever a screen is plugged in, never
-- stored. Two screens never share a place: the later one steps aside, again never stored.
local M = {}
local RECONCILE_DELAY_MS = 1
local FALLBACK_OUTPUT = "FALLBACK"
-- Wide colors need ten bits per channel: on eight, gradients band.
local WIDE_BITDEPTH = 10

-- Hyprland's default keeps SDR black at 0.2 nits, grey on a screen that goes darker.
local HDR_SDR_BLACK = 0.005

local function colors(spec, rule)
  spec.cm = rule.cm
  spec.bitdepth = rule.cm and WIDE_BITDEPTH
  if rule.cm == "hdr" then
    spec.sdr_min_luminance = HDR_SDR_BLACK
    spec.sdr_max_luminance = rule.white
  end
  return spec
end

-- As `fuze displays` decides: a connector rule wins, and twin screens (same description) cannot
-- be told apart by a description rule.
local function rule_for(rules, monitor)
  local twin = false
  for _, other in ipairs(hl.get_monitors()) do
    twin = twin or (other.name ~= monitor.name and other.description == monitor.description)
  end
  local described
  for _, rule in ipairs(rules) do
    if rule.name == monitor.name then
      return rule
    end
    local target = not twin and rule.description and hl.get_monitor("desc:" .. rule.description)
    described = described or (target and target.name == monitor.name and rule)
  end
  return described
end

local function fit(rules, host, monitor, internal)
  local rule = rule_for(rules, monitor) or {}
  if rule.scale then
    return
  end
  local host_rule = rule_for(host, monitor) or {}
  local scale = host_rule.scale
  if not scale then
    local command = string.format("fuze displays density %dx%d %dx%d%s", monitor.width, monitor.height,
      monitor.physical_width, monitor.physical_height, internal[monitor.name] and " --laptop" or "")
    local answer = io.popen(command)
    scale = tonumber(answer:read("l") or "")
    answer:close()
  end
  if scale and math.abs(scale - monitor.scale) > 0.005 then
    hl.monitor(colors({
      output = monitor.name,
      mode = rule.mode or host_rule.mode or string.format("%dx%d@%f", monitor.width, monitor.height, monitor.refresh_rate),
      position = rule.position or host_rule.position or "auto",
      scale = scale,
      transform = rule.rotation and rule.rotation // 90 or (host_rule.mode and 0 or monitor.transform),
      mirror = rule.mirror,
    }, rule))
    return true
  end
end

-- Rounded down: a fraction of a pixel shared with a neighbour is no overlap, and Hyprland could
-- not place the screen any further for it.
local function extent(monitor)
  local width, height = math.floor(monitor.width / monitor.scale), math.floor(monitor.height / monitor.scale)
  if monitor.transform % 2 == 1 then
    return height, width
  end
  return width, height
end

local function overlap(a, b)
  local a_width, a_height = extent(a)
  local b_width, b_height = extent(b)
  return a.x < b.x + b_width and b.x < a.x + a_width and a.y < b.y + b_height and b.y < a.y + a_height
end

-- A rule belongs to one screen and screens come and go, so two rules can claim the same place:
-- the pointer then shows on both screens and every click lands on both.
local function separate(rules, screens)
  for index, monitor in ipairs(screens) do
    for earlier = 1, index - 1 do
      if overlap(screens[earlier], monitor) then
        hl.monitor(colors({
          output = monitor.name,
          mode = string.format("%dx%d@%f", monitor.width, monitor.height, monitor.refresh_rate),
          position = "auto-right",
          scale = monitor.scale,
          transform = monitor.transform,
        }, rule_for(rules, monitor) or {}))
        -- The move is seen by the next pass, which judges the screens after this one.
        return
      end
    end
  end
end

local function configure(rule, output)
  hl.monitor(colors({
    output = output or (rule.description and ("desc:" .. rule.description) or rule.name),
    mode = rule.mode or "preferred",
    position = rule.position or "auto-right",
    scale = rule.scale or "auto",
    transform = (rule.rotation or 0) // 90,
    disabled = rule.enabled == false,
    mirror = rule.mirror,
  }, rule))
end

function M.apply(settings)
  local host = {}
  for _, rule in ipairs(settings.displays.monitors) do
    configure(rule)
  end
  configure({ position = "auto" }, "")

  local list = io.popen("fuze-hw-internal-display")
  local internal, disabled, saved = {}, {}, {}
  for name in list:lines() do
    internal[name] = true
  end
  list:close()
  -- Read once at startup; the switch event is authoritative thereafter, /proc can lag behind it.
  local closed = os.execute("fuze-hw-lid-closed") == true
  local unattended = false
  local function reconcile()
    local external, active, placed, fitted = false, {}, {}, false
    for _, monitor in ipairs(hl.get_monitors()) do
      active[monitor.name] = true
      if monitor.name ~= FALLBACK_OUTPUT and monitor.width > 0 and monitor.height > 0 then
        fitted = fit(settings.displays.monitors, host, monitor, internal) or fitted
        if not monitor.is_mirror then
          table.insert(placed, monitor)
        end
      end
      if internal[monitor.name] then
        saved[monitor.name] = rule_for(settings.displays.monitors, monitor)
      elseif monitor.name ~= FALLBACK_OUTPUT and not monitor.is_mirror and monitor.width > 0 and monitor.height > 0 then
        external = true
      end
    end
    if not fitted then
      separate(settings.displays.monitors, placed)
    end
    local lock = closed and not external
    if lock and not unattended then
      hl.dispatch(hl.dsp.exec_cmd("fuze-shell ipc call lock lock"))
    end
    unattended = lock
    for name in pairs(internal) do
      if closed and external then
        if active[name] and not disabled[name] then
          -- The panel's work takes the external screen only if the panel had the focus: otherwise
          -- the external screen already shows what is being worked on.
          local panel = hl.get_active_monitor()
          local workspace = panel and panel.name == name and panel.active_workspace
          local workspace_id = workspace and #hl.get_workspace_windows(workspace.name) > 0 and workspace.id
          disabled[name] = true
          hl.monitor({ output = name, disabled = true })
          if workspace_id then
            hl.timer(function()
              local moved = hl.get_workspace(workspace_id)
              moved.monitor:set_workspace({ workspace = workspace_id })
            end, { timeout = RECONCILE_DELAY_MS, type = "oneshot" })
          end
        end
      elseif disabled[name] then
        disabled[name] = nil
        configure(saved[name] or { position = "auto" }, name)
      end
    end
  end

  -- Monitor callbacks run during connection changes; wait until the compositor has finished.
  local pending = false
  local function schedule()
    if pending or (#hl.get_monitors() == 0 and not next(disabled)) then return end
    pending = true
    hl.timer(function()
      pending = false
      reconcile()
    end, { timeout = RECONCILE_DELAY_MS, type = "oneshot" })
  end
  hl.on("monitor.added", schedule)
  hl.on("monitor.removed", schedule)
  hl.on("monitor.layout_changed", schedule)
  hl.on("hyprland.start", schedule)
  hl.on("config.reloaded", schedule)
  return {
    host = function(rules)
      host = rules
      for _, rule in ipairs(rules) do
        local monitor = hl.get_monitor(rule.name)
        local merged = {}
        for field, value in pairs(rule) do merged[field] = value end
        for field, value in pairs(monitor and rule_for(settings.displays.monitors, monitor) or {}) do
          merged[field] = value
        end
        configure(merged, rule.name)
      end
      schedule()
    end,
    lid = function(value)
      closed = value
      schedule()
    end,
  }
end

return M
