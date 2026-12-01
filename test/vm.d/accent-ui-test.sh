#!/bin/bash
# Selecting an accent repaints a real slider in the same Settings window, in both modes.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"
before=$(addresses be.fuze.Settings)
shown=$(vm 'hyprctl monitors -j | jq -r ".[] | select(.focused) | .specialWorkspace.name"')
cleanup() {
  close_new be.fuze.Settings "$before" >/dev/null 2>&1 || true
  vm 'fuze config reset appearance.accent; fuze config reset appearance.mode' >/dev/null 2>&1 || true
  [[ -z $shown ]] || vm "hyprctl dispatch 'hl.dsp.workspace.toggle_special(\"${shown#special:}\")'" >/dev/null 2>&1 || true
}
trap cleanup EXIT
[[ -z $shown ]] || vm "hyprctl dispatch 'hl.dsp.workspace.toggle_special(\"${shown#special:}\")'" >/dev/null
vm 'fuze config set appearance.mode dark; fuze config set appearance.accent blue; nohup fuze-settings appearance >/tmp/fuze-accent-test.log 2>&1 &'
wait_for be.fuze.Settings 'hyprctl activewindow -j | jq -r .class' || fail "accent UI: Settings did not open"
read -r x y width < <(vm 'hyprctl activewindow -j | jq -r "[.at[0], .at[1], .size[0]] | @tsv"')
"$ROOT/tools/vm" click "$(( x + width - 92 ))" "$(( y + 192 ))"
key end
key ret
wait_for green 'fuze config get appearance.accent' || fail "accent UI: choosing green did not store the setting"
for mode in dark light; do
  vm "fuze config set appearance.mode '$mode'"
  hex=$(vm 'fuze config export | jq -r .theme.color.accent')
  read -r red green blue <<<"$(printf '%d %d %d' "0x${hex:1:2}" "0x${hex:3:2}" "0x${hex:5:2}")"
  # The Corner rounding slider's line, from the window's top: no tool in the guest locates a GTK
  # widget. A row added above it in Appearance moves it down by one row, 55 pixels.
  pixel="grim -g '$x,$(( y + 640 )) ${width}x1' -t ppm - | tail -c $(( width * 3 )) | od -An -v -tu1 | awk -v r=$red -v g=$green -v b=$blue '{ for (i=1; i<=NF; i++) { rgb[n % 3] = \$i; n++; if (n % 3 == 0 && rgb[0] == r && rgb[1] == g && rgb[2] == b) count++ } } END { print(count >= 20) }'"
  wait_for 1 "$pixel" || fail "accent UI: the $mode slider did not repaint live"
done
pass "accent UI: chosen in the panel, slider repainted live in dark and light"
