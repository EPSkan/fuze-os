-- Session-wide behaviour that is not a user setting.
local rgba = require("fuze.colors").rgba
local M = {}

function M.apply(settings)
  local cursor = settings.theme.cursor
  hl.env("XCURSOR_THEME", cursor.name)
  hl.env("XCURSOR_SIZE", tostring(cursor.size))
  hl.env("HYPRCURSOR_SIZE", tostring(cursor.size))
  hl.config({
    misc = {
      -- A git checkout rewriting the config mid-way would otherwise reload a half-written state.
      disable_autoreload = true,
      disable_hyprland_logo = true,
      disable_splash_rendering = true,
      -- Screens turned off by the idle timer come back on any input.
      key_press_enables_dpms = true,
      -- A shell that dies while locked is restarted and locks again (Lock.qml), instead of
      -- leaving Hyprland's "lockscreen app died" page.
      allow_session_lock_restore = true,
      -- The desktop keeps drawing under the lock, so the lock fades in over it and out onto it.
      -- Nothing shows through once it is in: the lock screen is opaque, and a dead one is replaced
      -- by Hyprland's own opaque page.
      session_lock_xray = true,
      mouse_move_enables_dpms = true,
      force_default_wallpaper = 0,
      -- What shows before the shell draws: the boot screen's black, in both modes, so nothing
      -- flashes between Plymouth, the login screen and the desktop.
      background_color = rgba(settings.theme.color.island),
    },
    -- Hyprland's own log lives in the runtime directory, gone with the reboot that ends a hang:
    -- its copy on stdout lands in the journal and survives it.
    debug = {
      enable_stdout_logs = true,
    },
    ecosystem = {
      no_update_news = true,
      no_donation_nag = true,
    },
  })
  -- Settings reads as a column of rows: wider is only empty margins, so it floats at its own
  -- width, as on a Mac, instead of taking a tile or a whole screen.
  hl.window_rule({
    name = "fuze-settings",
    match = { class = "^be\\.fuze\\.Settings$" },
    float = true,
    size = { 920, "monitor_h*0.8" },
    center = true,
  })
  -- In a VM (as the Mac launcher shows it) the pointer is the Mac's, in the guest's shape. It goes
  -- out on its own plane, not inside the picture, so it moves without waiting for a frame. The
  -- launcher's port is held open by fuze-display-link: test the ports directory instead.
  local ports = io.open("/dev/virtio-ports/")
  if ports then
    ports:close()
    hl.config({ cursor = { no_hardware_cursors = 0 } })
  end
end

return M
