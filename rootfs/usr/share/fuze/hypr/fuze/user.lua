-- The user's own Lua, loaded last. A mistake there must not take the session down.
local M = {}

function M.load()
  local home = os.getenv("XDG_CONFIG_HOME") or (os.getenv("HOME") .. "/.config")
  local path = home .. "/hypr/user.lua"
  local file = io.open(path)
  if not file then
    return
  end
  file:close()
  local ok, err = pcall(dofile, path)
  if not ok then
    hl.notification.create({ text = "user.lua: " .. tostring(err), timeout = 10000 })
  end
end

return M
