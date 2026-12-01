-- The login screen's compositor: the same screens, keyboard and look as the session, no
-- shortcuts, and only the greeter on screen. It quits when the greeter hands over to the session.
local root = os.getenv("FUZE_PATH")
package.path = root .. "/hypr/?.lua;" .. package.path

local settings = require("fuze.settings").load()
require("fuze.session").apply(settings)
require("fuze.monitors").apply(settings)
require("fuze.input").apply(settings)
require("fuze.look").apply(settings)

-- greetd drops its connection after a wrong password and the card cannot reconnect: the card exits
-- with an error and starts again, told to say why. A clean exit means the session was launched.
local card = "until qs -p " .. root .. "/shell/greeter.qml; do export FUZE_GREETER_RETRY=1; done"
hl.on("hyprland.start", function()
  hl.exec_cmd("sh -c '" .. card .. "; hyprctl dispatch \"hl.dsp.exit()\"'")
end)
