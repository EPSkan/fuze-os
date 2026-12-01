-- Keyboard, pointer and touchpad. An empty layout means the one chosen at install.
local M = {}

local function system_keyboard()
  local values = {}
  local file = io.open("/etc/vconsole.conf")
  if file then
    for line in file:lines() do
      local key, value = line:match("^%s*(XKB%u+)%s*=%s*\"?([^\"]*)\"?%s*$")
      if key then
        values[key] = value
      end
    end
    file:close()
  end
  return values.XKBLAYOUT or "us", values.XKBVARIANT or ""
end

function M.apply(settings)
  local input = settings.input
  local layout, variant = input.keyboard.layout, input.keyboard.variant
  if layout == "" then
    layout, variant = system_keyboard()
  end
  hl.config({
    input = {
      kb_layout = layout,
      kb_variant = variant,
      kb_options = input.keyboard.options,
      repeat_rate = input.keyboard.repeat_rate,
      repeat_delay = input.keyboard.repeat_delay,
      numlock_by_default = input.keyboard.numlock,
      sensitivity = input.pointer.speed,
      accel_profile = input.pointer.acceleration,
      left_handed = input.pointer.left_handed,
      scroll_factor = input.pointer.scroll_speed,
      natural_scroll = input.pointer.natural_scroll,
      touchpad = {
        natural_scroll = input.touchpad.natural_scroll,
        tap_to_click = input.touchpad.tap_to_click,
        disable_while_typing = input.touchpad.disable_while_typing,
        -- Two fingers pressing make the right click; else the bottom right corner does.
        clickfinger_behavior = input.touchpad.right_click ~= "areas",
        scroll_factor = input.touchpad.scroll_speed,
      },
    },
  })
  local fingers = input.touchpad.workspace_swipe
  if fingers == 3 or fingers == 4 then
    hl.gesture({ fingers = fingers, direction = "horizontal", action = "workspace" })
  end
end

return M
