#!/bin/bash
# Native and server decorations share minimize/restore; dragging keeps the title bar under the pointer.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

pixels() {
  local region=$1 bytes=$2 color=$3 tolerance=${4:-0}
  local red=$((16#${color:1:2})) green=$((16#${color:3:2})) blue=$((16#${color:5:2}))
  vm "grim -g '$region' -t ppm - | tail -c $bytes | od -An -v -tu1 | awk 'function near(a,b) { return a-b >= -$tolerance && a-b <= $tolerance } { for (i = 1; i <= NF; i++) { rgb[n % 3] = \$i; n++; if (n % 3 == 0 && near(rgb[0],$red) && near(rgb[1],$green) && near(rgb[2],$blue)) count++ } } END { print count + 0 }'"
}

class=be.fuze.controls
before=$(addresses "$class")
settings_before=$(addresses be.fuze.Settings)
cleanup() {
  if (( $? != 0 )); then
    "$ROOT/tools/vm" shot "$ROOT/build/window-controls-failure.png" >/dev/null 2>&1 || true
  fi
  "$ROOT/tools/vm" button left up >/dev/null 2>&1 || true
  close_new "$class" "$before" >/dev/null 2>&1 || true
  close_new be.fuze.Settings "$settings_before" >/dev/null 2>&1 || true
  close_new be.fuze.controls-browser "" >/dev/null 2>&1 || true
  # shellcheck disable=SC2016
  vm 'for key in enabled pinned show_running show_trash magnification autohide position; do fuze config reset dock.$key; done; fuze config reset theme.window.decoration; fuze config reset theme.window.control_style; fuze config reset theme.animation.enabled; hyprctl eval "hl.config({ binds = { drag_threshold = 0 } })"' >/dev/null 2>&1 || true
}
trap cleanup EXIT

vm 'fuze config set theme.animation.enabled false; fuze config set theme.window.decoration macos; fuze config set dock.enabled true; fuze config set dock.position bottom; fuze config set dock.autohide false; fuze config set dock.show_running false; fuze config set dock.show_trash false; fuze config set dock.magnification 1; fuze config set dock.pinned "[\"be.fuze.Settings\"]"; hyprctl dispatch "hl.dsp.focus({ workspace = 16 })" >/dev/null'
vm "hyprctl dispatch 'hl.dsp.exec_cmd(\"uwsm app -- ghostty --class=$class --title=Fuze-controls-test\")' >/dev/null"
wait_for true "hyprctl clients -j | jq 'any(.[]; .class == \"$class\")'" 60 || fail "controls: terminal did not open"
address=$(addresses "$class" | tail -n1)
client="hyprctl clients -j | jq '.[] | select(.address == \"$address\")'"
[[ $(vm "hyprctl -j decorations address:$address | jq '[.[] | select(.decorationName == \"Hyprbar\")] | length'") == 1 ]] \
  || fail "controls: the server-decorated terminal has no title bar"
bar_height=$(vm 'fuze config get theme.window.titlebar_height')
button_size=$(vm 'fuze config get theme.window.titlebar_button_size')
button_gap=$(vm 'fuze config get theme.window.titlebar_button_gap')
button_margin=$(vm 'fuze config get theme.window.titlebar_padding')
close_center=$(( button_margin + button_size / 2 ))
minimize_center=$(( close_center + 2 * (button_size + button_gap) ))

# The threshold case catches grabbing at the current cursor instead of the original press.
for threshold in 0 8; do
  vm "hyprctl eval 'hl.config({ binds = { drag_threshold = $threshold } })'; hyprctl dispatch 'hl.dsp.window.float({ window = \"address:$address\", action = \"off\" })'" >/dev/null
  wait_for false "$client | jq .floating" || fail "controls: terminal did not tile"
  read -r x y width < <(vm "$client | jq -r '\"\(.at[0]) \(.at[1]) \(.size[0])\"'")
  grab_x=$(( x + width / 2 ))
  grab_y=$(( y - bar_height / 2 ))
  "$ROOT/tools/vm" move "$grab_x" "$grab_y"
  "$ROOT/tools/vm" button left down
  "$ROOT/tools/vm" move $(( grab_x + 1 )) $(( grab_y + 1 ))
  "$ROOT/tools/vm" move $(( grab_x + threshold + 3 )) $(( grab_y + threshold + 3 ))
  wait_for true "$client | jq .floating" || fail "controls: title bar did not begin dragging"
  "$ROOT/tools/vm" move $(( grab_x + 100 )) $(( grab_y + 120 ))
  wait_for true "$client | jq '(.at[1] - $(( y + 120 )) | fabs) < 3'" \
    || fail "controls: title bar jumped while dragging (threshold $threshold)"
  "$ROOT/tools/vm" button left up
  wait_for false "$client | jq .floating" || fail "controls: a tiled window did not return to its layout"
  # These are independent drags, not the title bar’s double-click gesture.
  sleep 0.5
done

vm "hyprctl dispatch 'hl.dsp.window.float({ window = \"address:$address\", action = \"on\" })'; hyprctl dispatch 'hl.dsp.window.fullscreen({ window = \"address:$address\", mode = \"maximized\", action = \"set\" })'" >/dev/null
wait_for 1 "$client | jq .fullscreen" || fail "controls: maximize did not work"
read -r x y width < <(vm "$client | jq -r '\"\(.at[0]) \(.at[1]) \(.size[0])\"'")
grab_x=$(( x + width / 2 ))
grab_y=$(( y - bar_height / 2 ))
"$ROOT/tools/vm" move "$grab_x" "$grab_y"
"$ROOT/tools/vm" button left down
"$ROOT/tools/vm" move $(( grab_x + 1 )) $(( grab_y + 1 ))
"$ROOT/tools/vm" move $(( grab_x + 12 )) $(( grab_y + 12 ))
wait_for 0 "$client | jq .fullscreen" || fail "controls: dragging did not restore the maximized window"
"$ROOT/tools/vm" move $(( grab_x + 100 )) $(( grab_y + 120 ))
wait_for true "$client | jq '(.at[1] - $(( y + 120 )) | fabs) < 3'" || fail "controls: maximized title bar jumped"
"$ROOT/tools/vm" button left up

vm 'fuze config set theme.window.decoration windows11' >/dev/null
wait_for true 'hyprctl getoption plugin:hyprbars:caption_buttons -j | jq .bool' || fail "controls: Windows 11 kept circular server buttons"
caption_width=$(vm 'fuze config get theme.window.caption_button_width')
close_center=$(( caption_width / 2 ))
minimize_center=$(( close_center + 2 * caption_width ))
wait_for "':minimize,maximize,close'" 'gsettings get org.gnome.desktop.wm.preferences button-layout' || fail "controls: native buttons did not move to the right"
read -r x y width < <(vm "$client | jq -r '\"\(.at[0]) \(.at[1]) \(.size[0])\"'")
"$ROOT/tools/vm" click $(( x + width - minimize_center )) $(( y - bar_height / 2 ))
wait_for special:minimized "$client | jq -r .workspace.name" || fail "controls: the server minimize button did nothing"
vm "hyprctl dispatch 'hl.dsp.focus({ window = \"address:$address\" })'" >/dev/null
wait_for 16 "$client | jq -r .workspace.name" || fail "controls: keyboard focus did not restore the original workspace"
read -r x y width < <(vm "$client | jq -r '\"\(.at[0]) \(.at[1]) \(.size[0])\"'")
# Separate the double-click from the preceding drag.
sleep 0.5
"$ROOT/tools/vm" double-click $(( x + width / 2 )) $(( y - bar_height / 2 ))
wait_for 1 "$client | jq .fullscreen" || fail "controls: double-click did not maximize"
read -r x y width < <(vm "$client | jq -r '\"\(.at[0]) \(.at[1]) \(.size[0])\"'")
"$ROOT/tools/vm" move $(( x + width - close_center )) $(( y - bar_height / 2 ))
close_color=$(vm 'fuze config export | jq -r .theme.color.caption_close')
close_ink=$(vm 'fuze config export | jq -r .theme.color.caption_close_ink')
region="$(( x + width - caption_width )),$(( y - bar_height )) ${caption_width}x$bar_height"
bytes=$(( caption_width * bar_height * 3 ))
for _attempt in {1..30}; do
  (( $(pixels "$region" "$bytes" "$close_color") > 500 )) && break
  sleep 0.3
done
(( $(pixels "$region" "$bytes" "$close_color") > 500 )) || fail "controls: Windows close hover is not red"
icon=$(vm 'fuze config get theme.window.caption_icon_size')
region="$(( x + width - close_center - icon / 2 )),$(( y - bar_height / 2 - icon / 2 )) ${icon}x$icon"
# Diagonal strokes are antialiased; count the bright glyph inside its own bounds.
(( $(pixels "$region" "$((icon * icon * 3))" "$close_ink" 80) > 3 )) || fail "controls: Windows close hover lost its white symbol"
"$ROOT/tools/vm" click $(( x + width - close_center )) $(( y - bar_height / 2 ))
wait_for 0 "hyprctl clients -j | jq '[.[] | select(.address == \"$address\")] | length'" || fail "controls: the server close button did nothing"

vm 'fuze config set theme.window.decoration macos; hyprctl eval "hl.config({ binds = { drag_threshold = 0 } })"; hyprctl dispatch "hl.dsp.exec_cmd(\"uwsm app -- fuze-settings\")"' >/dev/null
wait_for true "hyprctl clients -j | jq 'any(.[]; .class == \"be.fuze.Settings\")'" 60 || fail "controls: Settings did not open"
settings=$(addresses be.fuze.Settings | tail -n1)
settings_client="hyprctl clients -j | jq '.[] | select(.address == \"$settings\")'"
[[ $(vm "hyprctl -j decorations address:$settings | jq '[.[] | select(.decorationName == \"Hyprbar\")] | length'") == 0 ]] \
  || fail "controls: Settings has two title bars"
close_center=$(( button_margin + button_size / 2 ))
workspace=$(vm "$settings_client | jq -r .workspace.name")
read -r x y < <(vm "$settings_client | jq -r '\"\(.at[0]) \(.at[1])\"'")
"$ROOT/tools/vm" click $(( x + close_center + button_size + button_gap )) $(( y + 24 ))
wait_for special:minimized "$settings_client | jq -r .workspace.name" || fail "controls: the native minimize button did nothing"
vm 'hyprctl reload; systemctl --user restart fuze-shell' >/dev/null
layers="hyprctl layers -j | jq '[.. | objects | select(.namespace? == \"fuze-dock\")] | length'"
wait_for 1 "$layers" 60 || fail "controls: dock did not return after restart"
read -r width height < <(vm "hyprctl monitors -j | jq -r '.[0] | \"\((.width / .scale) | floor) \((.height / .scale) | floor)\"'")
size=$(vm 'fuze config get dock.icon_size')
padding=$(vm 'fuze config get theme.dock.padding')
margin=$(vm 'fuze config get theme.window.gap_outer')
"$ROOT/tools/vm" click $(( width / 2 )) $(( height - margin - padding - size / 2 ))
wait_for "$workspace" "$settings_client | jq -r .workspace.name" || fail "controls: dock did not restore Settings to its workspace"
wait_for "$settings" 'hyprctl activewindow -j | jq -r .address' || fail "controls: restored Settings did not receive focus"
vm 'fuze config set theme.window.control_style colored' >/dev/null
profile=$(vm 'mktemp -d /tmp/fuze-controls-browser.XXXXXX')
vm "hyprctl dispatch 'hl.dsp.exec_cmd(\"uwsm app -- brave --class=be.fuze.controls-browser --user-data-dir=$profile --password-store=basic --disable-features=BraveP3A --new-window about:blank\")'" >/dev/null
wait_for true 'hyprctl clients -j | jq '\''any(.[]; .class == "be.fuze.controls-browser")'\''' 60 || fail "controls: browser did not open"
browser=$(addresses be.fuze.controls-browser | tail -n1)
vm "hyprctl dispatch 'hl.dsp.focus({window=\"address:$browser\"})'" >/dev/null
vm "hyprctl dispatch 'hl.dsp.window.fullscreen({window=\"address:$browser\",mode=\"maximized\",action=\"set\"})'" >/dev/null
wait_for "$browser" 'hyprctl activewindow -j | jq -r .address' || fail "controls: browser did not receive focus"
wait_for true "hyprctl activewindow -j | jq '.at[0] >= 0 and .at[1] >= 0 and .size[0] > 0 and .size[1] > 0'" || fail "controls: browser did not reach the screen"
wait_for 1 "jq '.extensions.theme.system_theme' '$profile/Default/Preferences'" || fail "controls: browser did not adopt the GTK theme"
[[ $(vm "hyprctl -j decorations address:$browser | jq '[.[] | select(.decorationName == \"Hyprbar\")] | length'") == 0 ]] || fail "controls: browser has two title bars"
read -r x y width < <(vm "hyprctl clients -j | jq -r '.[] | select(.address == \"$browser\") | \"\(.at[0]) \(.at[1]) \(.size[0])\"'")
# Three differently colored circles prove that GTK rendered our drawings, not its inherited glyphs.
for action in close minimize maximize; do
  color=$(vm "fuze config export | jq -r '.theme.color.control_$action'")
  count=0
  for _attempt in {1..20}; do
    count=$(pixels "$x,$y ${width}x$bar_height" "$((width * bar_height * 3))" "$color")
    ((count > 25)) && break
    sleep 0.3
  done
  ((count > 25)) || fail "controls: browser did not render the $action drawing"
done
vm 'fuze config set theme.window.decoration hyprland' >/dev/null
wait_for 0 'hyprctl plugin list -j | jq '\''[.[] | select(.name == "hyprbars")] | length'\''' || fail "controls: classic kept the server title bars"
wait_for "':close'" 'gsettings get org.gnome.desktop.wm.preferences button-layout' || fail "controls: classic kept extra buttons"
vm 'grep -q "windowcontrols > button > image { background: none;" ~/.config/gtk-4.0/fuze.css' || fail "controls: classic kept the button drawing"
pass "controls: three window styles, native/server actions, restoration and dragging without jumps"
