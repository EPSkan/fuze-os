-- Settings as one Lua table, produced by the fuze command: the only TOML parser in the system.
local M = {}

function M.load()
  local pipe = assert(io.popen("fuze config export --format lua"))
  local chunk = pipe:read("a")
  -- The exit status is unreliable here: Hyprland reaps children itself, so close() cannot see it.
  pipe:close()
  local loaded = load(chunk, "=fuze settings", "t", {})
  local settings = loaded and loaded()
  if type(settings) ~= "table" then
    error("`fuze config export --format lua` failed, run it in a terminal to see why")
  end
  return settings
end

return M
