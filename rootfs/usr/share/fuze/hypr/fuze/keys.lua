-- Shortcuts from settings, like "SUPER + SHIFT + W". A letter or digit names a physical key at its
-- US position and becomes a keycode, so the shortcut stays in place on AZERTY, QWERTZ, etc.
local M = {}

local CODES = {
  ["1"] = 10, ["2"] = 11, ["3"] = 12, ["4"] = 13, ["5"] = 14,
  ["6"] = 15, ["7"] = 16, ["8"] = 17, ["9"] = 18, ["0"] = 19,
  Q = 24, W = 25, E = 26, R = 27, T = 28, Y = 29, U = 30, I = 31, O = 32, P = 33,
  A = 38, S = 39, D = 40, F = 41, G = 42, H = 43, J = 44, K = 45, L = 46,
  Z = 52, X = 53, C = 54, V = 55, B = 56, N = 57, M = 58,
}

function M.combo(text)
  local parts = {}
  for part in text:gmatch("[^+%s]+") do
    parts[#parts + 1] = part
  end
  local key = parts[#parts]
  local code = #key == 1 and CODES[key:upper()]
  if code then
    parts[#parts] = "code:" .. code
  end
  return table.concat(parts, " + ")
end

return M
