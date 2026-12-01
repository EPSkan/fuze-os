echo "Keep the idle delays set by hand, now one set on battery and one plugged in"
for key in lock_after screen_off_after; do
  value=$(fuze config get "idle.$key" 2>/dev/null) || continue
  fuze config set "idle.battery.$key" "$value"
  fuze config set "idle.plugged.$key" "$value"
  fuze config reset "idle.$key"
done
for pair in sleep_on_battery_after:battery sleep_after:plugged; do
  value=$(fuze config get "idle.${pair%:*}" 2>/dev/null) || continue
  fuze config set "idle.${pair#*:}.sleep_after" "$value"
  fuze config reset "idle.${pair%:*}"
done
