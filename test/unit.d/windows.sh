#!/bin/bash
# Minimized windows return to their original workspace, including after a config reload.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
if ! command -v lua >/dev/null; then
  in_build_machine "${BASH_SOURCE[0]}"
fi
need_tools lua
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
cp -a "$ROOT/rootfs/usr/share/fuze/hypr" "$scratch/hypr"
touch "$scratch/hypr/hyprbars.so"
FUZE_PATH=$scratch lua - <<'LUA'
package.path = os.getenv("FUZE_PATH") .. "/hypr/?.lua;" .. package.path
local handlers, moved, buttons, focused, configured, shown = {}, {}, {}, nil, nil, nil
local window = { address = "0x12", mapped = true, workspace = { name = "7", config_name = "7" }, monitor = {}, tags = { "existing-tag" } }
local plugin = { load = function() end, hyprbars = { add_button = function(button) buttons[#buttons + 1] = button.icon end } }
hl = {
  plugin = plugin, config = function(value) configured = value.plugin.hyprbars end,
  on = function(event, callback) handlers[event] = callback end,
  get_window = function() return window end,
  get_active_window = function() return window end,
  get_active_special_workspace = function() return shown and { name = shown } end,
  dsp = {
    window = { tag = function(args) return function()
      local name = args.tag:sub(2)
      if args.tag:sub(1, 1) == "+" then
        window.tags[#window.tags + 1] = name
      else
        for index, tag in ipairs(window.tags) do
          if tag == name then table.remove(window.tags, index); break end
        end
      end
    end end, move = function(args) return function()
      moved[#moved + 1] = args.workspace
      window.workspace.name = args.workspace
      window.workspace.config_name = args.workspace
    end end },
    focus = function(args) return function() focused = args.window end end,
    workspace = { toggle_special = function(name) return function()
      shown = shown ~= "special:" .. name and "special:" .. name or nil
    end end },
  },
  dispatch = function(dispatcher) dispatcher() end,
}
local settings = { appearance = { mode = "dark" }, theme = {
  window = { titlebar_height = 32, titlebar_padding = 9, titlebar_button_size = 14, titlebar_button_gap = 9, decoration = "macos", caption_button_width = 46, caption_button_height = 32, caption_icon_size = 16 },
  color = { surface = "#111111", text = "#eeeeee" },
  font = { ui = "Inter", px = { subheadline = 13 } },
} }
local windows = require("fuze.windows")
local api = windows.setup(settings)
assert(table.concat(buttons, ",") == "close,minimize,maximize")
assert(configured.enabled and configured.bar_buttons_alignment == "left" and not configured.caption_buttons)
buttons = {}
settings.theme.window.decoration = "windows11"
windows.setup(settings)
assert(table.concat(buttons, ",") == "close,maximize,minimize")
assert(configured.enabled and configured.bar_buttons_alignment == "right" and configured.caption_buttons)
assert(configured.bar_button_padding == 0 and configured.button_assets:match("window%-windows11%-$"))
buttons = {}
settings.theme.window.decoration = "hyprland"
windows.setup(settings)
assert(not configured.enabled and #buttons == 0)
local animations = {}
window.monitor.name = "Virtual-1"
window.animate_to_dock = function(_, x, y, width, height, edge, duration, restoring, genie)
  animations[#animations + 1] = { x, y, width, height, edge, duration, restoring, genie }
end
api.targets("Virtual-2", { [window.address] = { 4, 5, 48, 48 } }, 1, 550, true)
api.minimize()
assert(#animations == 0)
api.minimize()
assert(#moved == 1 and moved[1] == "special:minimized")
api = windows.setup(settings)
api.targets("Virtual-1", { [window.address] = { 10, 20, 48, 48 } }, 2, 550, true)
api.activate("address:0x12")
assert(#animations == 1 and animations[1][7] and animations[1][8] and animations[1][5] == 2)
api.targets("Virtual-1", {}, 2, 0, false)
assert(moved[2] == "7" and focused == window)
window.workspace.name = "special:files"
window.workspace.config_name = "special:files"
api.minimize()
api.activate("address:0x12")
assert(moved[4] == "special:files")
window.workspace.name = "project"
window.workspace.config_name = "name:project"
api.minimize()
window.tags = { "existing-tag" }
api.activate("address:0x12")
assert(#moved == 5)
window.workspace.name = "3.14"
window.workspace.config_name = "name:3.14"
api.minimize()
api.activate("address:0x12")
assert(moved[7] == "name:3.14")
api.minimize()
-- Focusing a minimized window shows its hidden workspace before the window leaves it.
shown = "special:minimized"
handlers["window.active"](window)
assert(moved[9] == "name:3.14" and shown == nil)
handlers["window.active"](nil)
handlers["window.active"]({ mapped = false })
handlers["window.active"]({})
assert(#window.tags == 1 and window.tags[1] == "existing-tag")
LUA
pass "windows: minimization is idempotent, survives reload and restores the original workspace"
mkdir -p "$scratch/bin" "$scratch/home"
cat > "$scratch/bin/fuze" <<'STUB'
#!/bin/bash
[[ $* == appearance ]] || exit 1
printf 'applied\n' >> "$HOME/applied"
STUB
cat > "$scratch/bin/sudo" <<'STUB'
#!/bin/bash
[[ $* == "bash $FUZE_PATH/configure-repository" ]] || exit 1
printf 'configured\n' >> "$HOME/configured"
STUB
chmod +x "$scratch/bin/fuze" "$scratch/bin/sudo"
for _ in 1 2; do
  HOME=$scratch/home FUZE_PATH=$ROOT/rootfs/usr/share/fuze PATH=$scratch/bin:$PATH bash "$ROOT/migrations/1791330640.sh" >/dev/null
done
[[ $(wc -l < "$scratch/home/applied") -eq 2 ]] || fail "windows: migration did not apply appearance twice"
[[ $(wc -l < "$scratch/home/configured") -eq 2 ]] || fail "windows: migration did not configure the repository twice"
pass "windows: migration applies appearance and repository configuration idempotently"
