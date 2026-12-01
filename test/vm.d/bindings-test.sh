#!/bin/bash
# Shortcuts follow physical keys: the terminal shortcut works whatever the keyboard layout.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

vm 'hyprctl dispatch "hl.dsp.focus({ workspace = 9 })" >/dev/null'
existing=$(addresses com.mitchellh.ghostty)
before=$(vm "$(count_of com.mitchellh.ghostty)")
key meta_l spc
# 60 tries: the first launch after boot builds caches and takes several seconds.
wait_for $((before + 1)) "$(count_of com.mitchellh.ghostty)" 60 \
  || fail "bindings: Super+Space did not open the terminal"
close_new com.mitchellh.ghostty "$existing"
pass "bindings: Super+Space opens the terminal"
