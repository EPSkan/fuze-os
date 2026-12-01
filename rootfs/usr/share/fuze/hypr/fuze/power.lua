-- The power key on a computer (power.key): a short press locks, then sleeps. logind ignores the key
-- (10-fuze.conf), as only the desktop knows whether the screens are off; a long press stays the
-- firmware's. A VM leaves the key to its host, whose shutdown request logind handles (90-vm.conf).
local M = {}
-- The press that wakes the computer reaches the session again once it is back: presses this soon
-- after waking only turn the screens on (a second sleep right after waking, docs/pitfalls.md).
local RESUME_GRACE = 5
-- The clock is read every second: a longer gap between two reads is a sleep. The key can arrive
-- before the first read after waking, so the key reads the gap too.
local TICK_MS = 1000
local TICK_GAP = 2

-- Whether a press puts the computer to sleep, at `now`, the clock last read at `ticked`, the
-- computer last woken at `woken` (seconds).
function M.sleeps(now, ticked, woken, screens_on)
  return screens_on and now - ticked <= TICK_GAP and now - woken >= RESUME_GRACE
end

function M.apply(settings)
  if settings.power.key ~= "suspend" or os.execute("fuze-hw-virtual") == true then
    return
  end
  local ticked, woken, started = os.time(), 0, false
  -- A timer needs the running compositor, with its screens: none while the config is only
  -- verified, though that run reports a reload too.
  local function start()
    if started or #hl.get_monitors() == 0 then return end
    started = true
    hl.timer(function()
      local now = os.time()
      if now - ticked > TICK_GAP then
        woken = now
      end
      ticked = now
    end, { timeout = TICK_MS, type = "repeat" })
  end
  hl.on("hyprland.start", start)
  hl.on("config.reloaded", start)
  hl.bind("XF86PowerOff", function()
    local screens_on = true
    for _, monitor in ipairs(hl.get_monitors()) do
      screens_on = screens_on and monitor.dpms_status
    end
    if M.sleeps(os.time(), ticked, woken, screens_on) then
      hl.dispatch(hl.dsp.exec_cmd("fuze session suspend"))
    end
  end, { locked = true })
end

return M
