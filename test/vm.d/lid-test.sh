#!/bin/bash
# A computer sleeps when its lid closes (ADR 0050); the VM, which has none, never does, and the lid
# a test plays keeps a session with a usable external screen open.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

# logind reads its drop-ins again on SIGHUP, sessions untouched.
vm 'sudo systemctl kill -s HUP systemd-logind'
lid='busctl get-property org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager HandleLidSwitch'
wait_for 's "ignore"' "$lid" || fail "lid: the VM would sleep on a played lid"
pass "lid: the VM ignores its played lid"

# The VM has no lid: a guest-only uinput switch named like a laptop's plays one.
trap input_stop EXIT
input_start lid
locked='fuze-shell ipc call lock isLocked'
wait_for false "$locked" || fail "lid: already locked at start"
screens=$(vm 'hyprctl monitors -j | jq length')
input_send 1
sleep 1
[[ $(vm "$locked") == false ]] || fail "lid: a usable external screen was locked"
input_send 0
# The VM has no screen of its own (no eDP): every screen stays on, lid closed or open.
vm '! fuze-hw-internal-display' || fail "lid: the VM's virtual screen taken for the computer's own"
[[ $(vm 'hyprctl monitors -j | jq length') == "$screens" ]] || fail "lid: a screen went off with the lid"
pass "lid: closing with a usable external screen keeps the session open"
