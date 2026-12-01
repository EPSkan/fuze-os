-- Fuze OS session config, started by fuze-session with --config pointing here.
-- Settings come from `fuze config export`. Users change them in the Settings app, with
-- `fuze config set`, or add their own Lua in ~/.config/hypr/user.lua. Never edit this tree.

local root = os.getenv("FUZE_PATH")
if not root then
  error("FUZE_PATH is not set: start the session through fuze-session")
end

-- hyprctl reload re-runs this file but keeps required modules cached: drop ours so changes apply.
for name in pairs(package.loaded) do
  if name == "fuze" or name:match("^fuze%.") then
    package.loaded[name] = nil
  end
end
package.path = root .. "/hypr/?.lua;" .. package.path

local settings = require("fuze.settings").load()

-- Global on purpose: the shell reaches this API through `hyprctl eval`.
fuze = { settings = settings }
require("fuze.workspaces").setup()

require("fuze.session").apply(settings)
fuze.monitors = require("fuze.monitors").apply(settings)
require("fuze.input").apply(settings)
require("fuze.look").apply(settings)
fuze.windows = require("fuze.windows").setup(settings)
require("fuze.pip").apply(settings)
fuze.pads = require("fuze.pads").setup(settings)
require("fuze.binds").apply(settings, fuze.pads)
require("fuze.power").apply(settings)

require("fuze.user").load()
