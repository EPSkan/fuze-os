#!/bin/bash
# An app that exhausts memory dies, the session stays: Hyprland and the shell keep their PID, and
# systemd-oomd watches app.slice, where uwsm starts every app. A hog this fast is taken by the
# kernel first; oomd acts on a slower one that keeps the machine reclaiming for 30 s.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

unit=fuze-memory-test
cleanup() { vm "systemctl --user stop $unit; systemctl --user reset-failed $unit" >/dev/null 2>&1 || true; }
trap cleanup EXIT

vm 'swapon --show=NAME --noheadings | grep -q zram' || fail "memory: no swap on zram"
vm 'oomctl | grep -q "Path: .*/app.slice$"' || fail "memory: systemd-oomd does not watch app.slice"
session=$(vm 'pgrep -x Hyprland; pgrep -f "quickshell|qs " | head -n1')

vm "systemd-run --user --quiet --slice=app.slice --unit=$unit -p RuntimeMaxSec=150 python3 -c 'a = []
while True: a.append(bytes([1]) * (1 << 20))'"
wait_for oom-kill "systemctl --user show -p Result --value $unit" 200 || fail "memory: the app that exhausts memory still runs"
[[ $(vm 'pgrep -x Hyprland; pgrep -f "quickshell|qs " | head -n1') == "$session" ]] ||
  fail "memory: Hyprland or the shell restarted"
pass "memory: the app that exhausts memory dies, the session stays"
