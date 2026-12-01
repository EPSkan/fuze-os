#!/bin/bash
# An authentication window opens outside a scratchpad and its owner closes only that window.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"
vm 'bash -s' <<'GUEST'
set -euo pipefail
probe=$(mktemp -d)
origin_pid="" auth_pid="" browser_pid=""
cleanup() {
  [[ -z $auth_pid ]] || kill "$auth_pid" 2>/dev/null || true
  [[ -z $origin_pid ]] || kill "$origin_pid" 2>/dev/null || true
  [[ -z $browser_pid ]] || kill "$browser_pid" 2>/dev/null || true
  rm -rf "$probe"
}
trap cleanup EXIT
for window in origin auth; do
  mkdir "$probe/$window"
  cat > "$probe/$window/shell.qml" <<QML
import QtQuick
import Quickshell
ShellRoot { FloatingWindow { title: "accounts-$window"; implicitWidth: 400; implicitHeight: 400 } }
QML
done
hyprctl dispatch 'hl.dsp.workspace.toggle_special("accounts-test")' >/dev/null
quickshell -p "$probe/origin" > "$probe/origin.log" 2>&1 & origin_pid=$!
for _attempt in {1..30}; do
  origin=$(hyprctl clients -j | jq -r '.[] | select(.title == "accounts-origin") | .address')
  [[ -z $origin ]] || break
  sleep 0.1
done
[[ -n $origin ]]
hyprctl dispatch "hl.dsp.focus({ window = \"address:$origin\" })" >/dev/null
owner="accounts-window-test-$$"
hyprctl eval "fuze.pads.authentication(\"org.quickshell\",\"$owner\")" >/dev/null
quickshell -p "$probe/auth" > "$probe/auth.log" 2>&1 & auth_pid=$!
for _attempt in {1..30}; do
  auth=$(hyprctl clients -j | jq -r '.[] | select(.title == "accounts-auth") | .address')
  [[ -z $auth ]] || break
  sleep 0.1
done
[[ -n $auth ]]
hyprctl clients -j | jq -e '.[] | select(.title == "accounts-auth") | .floating and (.workspace.name | startswith("special:") | not)' >/dev/null
hyprctl eval 'fuze.pads.finish_authentication("unrelated-owner")' >/dev/null
hyprctl clients -j | jq -e '.[] | select(.title == "accounts-auth")' >/dev/null
hyprctl eval "fuze.pads.finish_authentication(\"$owner\")" >/dev/null
for _attempt in {1..30}; do
  hyprctl clients -j | jq -e 'any(.[]; .title == "accounts-auth") | not' >/dev/null && break
  sleep 0.1
done
hyprctl clients -j | jq -e 'any(.[]; .title == "accounts-auth") | not' >/dev/null
kill "$auth_pid"
wait "$auth_pid" || true
auth_pid=""
hyprctl clients -j | jq -e 'any(.[]; .title == "accounts-origin") and (any(.[]; .title == "accounts-auth") | not)' >/dev/null
brave --ozone-platform=wayland --no-first-run --user-data-dir="$probe/browser" --new-window about:blank > "$probe/browser.log" 2>&1 & browser_pid=$!
for _attempt in {1..50}; do
  original=$(hyprctl clients -j | jq -r --argjson pid "$browser_pid" '.[] | select(.pid == $pid) | .address')
  [[ -z $original ]] || break
  sleep 0.1
done
[[ -n $original ]]
hyprctl eval "fuze.pads.authentication(\"brave-browser\",\"$owner\")" >/dev/null
brave --ozone-platform=wayland --user-data-dir="$probe/browser" --new-window about:blank >> "$probe/browser.log" 2>&1
for _attempt in {1..50}; do
  auth=$(hyprctl clients -j | jq -r --argjson pid "$browser_pid" --arg original "$original" '.[] | select(.pid == $pid and .address != $original) | .address')
  [[ -z $auth ]] || break
  sleep 0.1
done
[[ -n $auth ]]
hyprctl clients -j | jq -e --arg auth "$auth" '.[] | select(.address == $auth) | .floating and (.workspace.name | startswith("special:") | not)' >/dev/null
hyprctl eval "fuze.pads.finish_authentication(\"$owner\")" >/dev/null
for _attempt in {1..30}; do
  hyprctl clients -j | jq -e --arg auth "$auth" 'any(.[]; .address == $auth) | not' >/dev/null && break
  sleep 0.1
done
hyprctl clients -j | jq -e --arg auth "$auth" --arg original "$original" 'any(.[]; .address == $original) and (any(.[]; .address == $auth) | not)' >/dev/null
GUEST
pass "authentication: Qt and Brave windows float outside scratchpads and close without touching existing windows"
