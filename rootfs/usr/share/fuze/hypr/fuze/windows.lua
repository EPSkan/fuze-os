local rgba = require("fuze.colors").rgba
local tag_with = require("fuze.tags").tag_with
local MINIMIZED_TAG = "fuze-minimized:"
local TARGET_LIFETIME = 3
local M = {}

function M.setup(settings)
  local api = {}
  local targets = {}

  function api.targets(output, entries, edge, duration, genie)
    targets[output] = { entries = entries, edge = edge, duration = duration, genie = genie, updated = os.time() }
  end

  local function animate(window, restoring)
    local target = window.monitor and targets[window.monitor.name]
    local rect = target and target.entries[window.address]
    if window.animate_to_dock and rect and os.time() - target.updated <= TARGET_LIFETIME then
      return window:animate_to_dock(rect[1], rect[2], rect[3], rect[4], target.edge, target.duration, restoring, target.genie)
    end
    return false
  end

  function api.minimize(selector)
    local window = selector and hl.get_window(selector) or hl.get_active_window()
    if not window or tag_with(window, MINIMIZED_TAG) then
      return
    end
    -- Lua is recreated on reload; a window's manual tags live as long as the window.
    local saved = window.workspace.config_name
    local animated = animate(window, false)
    hl.dispatch(hl.dsp.window.tag({ window = window, tag = "+" .. MINIMIZED_TAG .. saved }))
    local monitor = window.monitor
    hl.dispatch(hl.dsp.window.move({ window = window, workspace = "special:minimized", follow = false }))
    local shown = hl.get_active_special_workspace(monitor)
    if shown and shown.name == saved and #hl.get_workspace_windows(shown.name) == 0 then
      hl.dispatch(hl.dsp.workspace.toggle_special(shown.name:sub(9)))
    end
    return animated
  end

  function api.activate(selector)
    local window = hl.get_window(selector)
    if not window then
      return
    end
    local saved, tag = tag_with(window, MINIMIZED_TAG)
    if saved then
      hl.dispatch(hl.dsp.window.tag({ window = window, tag = "-" .. tag }))
      if window.workspace.name == "special:minimized" then
        hl.dispatch(hl.dsp.window.move({ window = window, workspace = saved, follow = false }))
        -- Focusing a minimized window shows its hidden workspace first: left open, it dims the screen.
        local shown = hl.get_active_special_workspace(window.monitor)
        if shown and shown.name == "special:minimized" then
          hl.dispatch(hl.dsp.workspace.toggle_special("minimized"))
        end
      end
    end
    hl.dispatch(hl.dsp.focus({ window = window }))
    if saved then
      return animate(window, true)
    end
  end

  hl.on("window.active", function(window)
    if window and window.mapped and tag_with(window, MINIMIZED_TAG) then
      api.activate("address:" .. window.address)
    end
  end)

  local theme = settings.theme
  local style = theme.window.decoration
  if style == "hyprland" then
    if hl.plugin.hyprbars then
      hl.config({ plugin = { hyprbars = { enabled = false } } })
    end
    return api
  end
  local library = os.getenv("FUZE_PATH") .. "/hypr/hyprbars.so"
  assert(io.open(library), "Fuze window controls require the matching Hyprbars package"):close()
  hl.plugin.load(library)
  -- Plugins load after the initial parse, then Hyprland runs the configuration again.
  if not hl.plugin.hyprbars then
    return api
  end
  hl.config({ plugin = { hyprbars = {
    enabled = true,
    bar_part_of_window = true,
    bar_precedence_over_border = true,
    bar_height = style == "windows11" and theme.window.caption_button_height or theme.window.titlebar_height,
    bar_color = rgba(theme.color.surface),
    col = { text = rgba(theme.color.text) },
    bar_text_font = theme.font.ui,
    bar_text_size = math.floor(theme.font.px.subheadline + 0.5),
    bar_buttons_alignment = style == "macos" and "left" or "right",
    bar_padding = style == "windows11" and 0 or theme.window.titlebar_padding,
    bar_button_padding = style == "windows11" and 0 or theme.window.titlebar_button_gap,
    caption_buttons = style == "windows11",
    button_assets = (os.getenv("XDG_DATA_HOME") or (os.getenv("HOME") .. "/.local/share"))
      .. "/themes/fuze" .. (settings.appearance.mode == "dark" and "-dark" or "")
      .. "/gtk-3.0/window-" .. style .. "-",
    icon_on_hover = style == "macos",
    inactive_button_color = rgba(theme.color.text),
    on_double_click = "hyprctl dispatch 'hl.dsp.window.fullscreen({ mode = \"maximized\" })'",
  } } })
  local buttons = {
    { icon = "close", color = "control_close", action = "hyprctl dispatch 'hl.dsp.window.close()'" },
    { icon = "maximize", color = "control_maximize", action = "hyprctl dispatch 'hl.dsp.window.fullscreen({ mode = \"maximized\" })'" },
    { icon = "minimize", color = "control_minimize", action = "hyprctl eval 'fuze.windows.minimize()'" },
  }
  if style == "macos" then
    buttons[2], buttons[3] = buttons[3], buttons[2]
  end
  for _, button in ipairs(buttons) do
    local colored = style == "macos" and theme.window.control_style == "colored"
    hl.plugin.hyprbars.add_button({
      bg_color = rgba(style == "windows11" and theme.color.surface or colored and theme.color[button.color] or theme.color.text),
      fg_color = rgba(style == "windows11" and theme.color.text or colored and theme.color.control_ink or theme.color.surface),
      size = style == "windows11" and theme.window.caption_button_width or theme.window.titlebar_button_size,
      icon = button.icon, action = button.action,
    })
  end
  return api
end

return M
