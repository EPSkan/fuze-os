-- Hyprland in memory, for the tests of the compositor's Lua (pads.lua, pip.lua): windows on named
-- workspaces, one special workspace shown, every dispatch applied at once and logged. A test sets
-- the state it needs on the returned table, and replaces what it must watch.
local M = {}

function M.new()
  local fake = { windows = {}, handlers = {}, rules = {}, log = {}, shown = nil, active = nil }
  local function act(kind, args, apply)
    return function()
      fake.log[#fake.log + 1] = { kind = kind, args = args }
      if apply then apply(args) end
    end
  end
  hl = {
    workspace_rule = function() end,
    window_rule = function(rule) fake.rules[rule.name] = rule end,
    on = function(event, handler) fake.handlers[event] = handler end,
    timer = function() end,
    get_windows = function() return fake.windows end,
    get_workspace_windows = function(name)
      local found = {}
      for _, window in ipairs(fake.windows) do
        if window.workspace.name == name then found[#found + 1] = window end
      end
      return found
    end,
    get_active_window = function() return fake.active end,
    get_active_special_workspace = function() return fake.shown and { name = fake.shown } end,
    get_monitor = function() return fake.neighbour end,
    dispatch = function(action) action() end,
    dsp = {
      exec_cmd = function(command) return act("exec", command) end,
      window = {
        move = function(args) return act("move", args, function()
          if not args.direction then
            args.window.workspace = { id = args.workspace, name = tostring(args.workspace) }
          end
        end) end,
        float = function(args) return act("float", args, function()
          if not args.window then return end
          if args.action == "on" or args.action == "off" then
            args.window.floating = args.action == "on"
          else
            args.window.floating = not args.window.floating
          end
        end) end,
        tag = function(args) return act("tag", args, function()
          local name = args.tag:sub(2)
          if args.tag:sub(1, 1) == "+" then
            table.insert(args.window.tags, name)
          else
            for index, tag in ipairs(args.window.tags) do
              if tag == name then table.remove(args.window.tags, index) break end
            end
          end
        end) end,
        resize = function(args) return act("resize", args, function() args.window.size = { args.x, args.y } end) end,
        center = function(args) return act("center", args, function() args.window.centered = true end) end,
        close = function(args) return act("close", args) end,
        fullscreen = function(args) return act("fullscreen", args, function() args.window.fullscreen = 0 end) end,
      },
      workspace = {
        toggle_special = function(name) return act("toggle", name, function()
          fake.shown = fake.shown ~= "special:" .. name and "special:" .. name or nil
        end) end,
      },
      focus = function(args) return act("focus", args, function()
        if args.window then fake.focused = args.window end
        if args.monitor then fake.focused_monitor = args.monitor end
      end) end,
    },
  }
  return fake
end

-- The log entries of one kind.
function M.only(fake, kind)
  local found = {}
  for _, entry in ipairs(fake.log) do
    if entry.kind == kind then found[#found + 1] = entry.args end
  end
  return found
end

return M
