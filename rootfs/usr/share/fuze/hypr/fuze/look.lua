-- Window chrome and motion, from the active theme; everything else Hyprland does, from the
-- hyprland settings domain.
local rgba = require("fuze.colors").rgba
local M = {}

-- Each animation's duration, curve or spring, from the theme's motion vocabulary (ADR 0043), which
-- `fuze config export` gives in Hyprland's units. Windows that open or move ride a spring, as
-- Hyprland's default config does: it arrives and settles. On a strong ease-out the last few percent
-- dragged on for half the animation, so a window going full screen left a band of wallpaper along
-- its far edges for that long. Animations off is reduced motion: what `moves` stays still,
-- workspaces crossfade, fades and colour changes are left.
local ANIMATIONS = {
  { leaf = "global", duration = "other", curve = "out" },
  { leaf = "windowsIn", duration = "window_open", spring = "window", style = "popin 87%", moves = true },
  { leaf = "windowsOut", duration = "window_close", curve = "out", style = "popin 87%", moves = true },
  { leaf = "windowsMove", duration = "window_move", spring = "window", moves = true },
  { leaf = "fade", duration = "window_fade", curve = "out" },
  { leaf = "layers", duration = "layer", curve = "out", style = "fade" },
  -- Switching workspaces: their style is the user's choice (theme.animation.workspace), on a
  -- curve that overshoots as much as they chose.
  { leaf = "workspaces", duration = "workspace_switch", curve = "workspace", style = "workspace" },
  { leaf = "specialWorkspace", duration = "pad", curve = "out", style = "fade" },
}

function M.apply(settings)
  local theme = settings.theme
  hl.config({
    general = {
      gaps_in = theme.window.gap_inner,
      gaps_out = theme.window.gap_outer,
      border_size = theme.window.border,
      col = {
        active_border = rgba(theme.color.border_active),
        inactive_border = rgba(theme.color.border_inactive),
      },
    },
    decoration = {
      rounding = theme.window.radius,
      shadow = {
        enabled = theme.shadow.enabled,
        range = theme.shadow.range,
        render_power = theme.shadow.power,
        color = rgba(theme.color.shadow),
      },
      blur = {
        enabled = theme.blur.enabled,
        size = theme.blur.size,
        passes = theme.blur.passes,
      },
    },
    -- Tabs share the window outline; the bar fills each tab like a card, the current one lighter.
    group = {
      col = {
        border_active = rgba(theme.color.border_active),
        border_inactive = rgba(theme.color.border_inactive),
        border_locked_active = rgba(theme.color.border_active),
        border_locked_inactive = rgba(theme.color.border_inactive),
      },
      groupbar = {
        font_family = theme.font.ui,
        -- Follows the desktop's text size (Settings, Fonts), as every other label does.
        font_size = math.floor(theme.font.px.subheadline + 0.5),
        gradients = true,
        indicator_height = 0,
        col = {
          active = rgba(theme.color.card),
          inactive = rgba(theme.color.sidebar),
          locked_active = rgba(theme.color.card),
          locked_inactive = rgba(theme.color.sidebar),
        },
        text_color = rgba(theme.color.text),
        text_color_inactive = rgba(theme.color.text_dim),
        text_color_locked_active = rgba(theme.color.text),
        text_color_locked_inactive = rgba(theme.color.text_dim),
      },
    },
  })

  -- Every other option, under Hyprland's own names (hyprland.toml): after the theme, which
  -- shares no key with it.
  hl.config(settings.hyprland)

  local motion = theme.animation.hyprland
  local workspace = theme.animation.enabled and theme.animation.workspace or "fade"
  for name, points in pairs(motion.curves) do
    hl.curve(name, { type = "bezier", points = { { points[1], points[2] }, { points[3], points[4] } } })
  end
  for name, spring in pairs(motion.springs) do
    hl.curve(name, { type = "spring", mass = spring.mass, stiffness = spring.stiffness, dampening = spring.dampening })
  end
  for _, animation in ipairs(ANIMATIONS) do
    hl.animation({
      leaf = animation.leaf,
      enabled = theme.animation.enabled or not animation.moves,
      speed = motion.speeds[animation.duration],
      bezier = animation.curve,
      spring = animation.spring,
      style = animation.style == "workspace" and workspace or animation.style,
    })
  end
end

return M
