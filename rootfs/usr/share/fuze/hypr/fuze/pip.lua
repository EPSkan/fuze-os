-- Picture-in-picture videos, kept in sight while one works elsewhere: on every workspace, in a
-- corner, and never taking the focus, neither as they open nor under the pointer; a click still
-- gives it.
local M = {}
-- Their windows, named by the browser in its language (Firefox, Chromium).
local TITLE = "(?i)picture.?in.?picture|incrustation vid[ée]o"
M.TAG = "fuze-pip"

function M.apply(settings)
  local theme = settings.theme
  local width, gap = theme.pip.width, theme.window.gap_outer
  hl.window_rule({
    name = "fuze-pip",
    match = { title = TITLE },
    tag = "+" .. M.TAG,
    float = true,
    pin = true,
    no_initial_focus = true,
    no_follow_mouse = true,
    keep_aspect_ratio = true,
    size = { "monitor_w*" .. width, "monitor_w*" .. width * 9 / 16 },
    -- Under the bar, as far from the edges as the tiled windows.
    move = { "(monitor_w-window_w-" .. gap .. ")", tostring(2 * gap + theme.island.height) },
  })
end

return M
