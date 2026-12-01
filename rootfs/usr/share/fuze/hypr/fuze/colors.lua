-- Theme colors are "#rrggbb" or "#rrggbbaa"; Hyprland wants "rgba(rrggbbaa)".
local M = {}

function M.rgba(hex)
  local digits = hex:gsub("^#", "")
  if #digits == 6 then
    digits = digits .. "ff"
  end
  assert(#digits == 8 and digits:match("^%x+$"), "invalid theme color: " .. hex)
  return "rgba(" .. digits .. ")"
end

return M
