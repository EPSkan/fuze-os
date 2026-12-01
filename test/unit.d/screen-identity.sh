#!/bin/bash
# The compositor config names a screen's stored rule as `fuze displays` does, on the cases the
# CLI and the shell share (test/unit.d/shell/screen-cases.json).
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools lua jq

cases=$(jq -r 'def lua: if type == "array" then "{" + (map(lua) | join(",")) + "}"
  elif type == "object" then "{" + (to_entries | map("[\(.key | tojson)]=\(.value | lua)") | join(",")) + "}"
  elif . == null then "false" else tojson end; "return " + lua' "$ROOT/test/unit.d/shell/screen-cases.json")
lua - "$ROOT" "$cases" <<'LUA'
local monitors = dofile(arg[1] .. "/rootfs/usr/share/fuze/hypr/fuze/monitors.lua")
io.popen = function() return { lines = function() return function() end end, close = function() end } end
os.execute = function() return false end
for _, case in ipairs(load(arg[2])()) do
  local applied = {}
  hl = {
    on = function() end,
    timer = function() end,
    get_monitors = function() return case.screens end,
    get_monitor = function(selector)
      for _, screen in ipairs(case.screens) do
        if selector == screen.name or selector == "desc:" .. screen.description then return screen end
      end
    end,
    monitor = function(rule) applied[rule.output] = rule.scale end,
  }
  local rules, host = {}, {}
  for index, entry in ipairs(case.entries) do
    rules[index] = { name = entry.name, description = entry.description, scale = index }
  end
  for index, screen in ipairs(case.screens) do host[index] = { name = screen.name } end
  monitors.apply({ displays = { monitors = rules } }).host(host)
  for index, screen in ipairs(case.screens) do
    local expected = case.expected[index] and case.expected[index] + 1 or "auto"
    assert(applied[screen.name] == expected, case.case .. ": " .. screen.name .. " took " .. tostring(applied[screen.name]))
  end
end
LUA
pass "screen identity: monitors.lua names screens as fuze displays does"
