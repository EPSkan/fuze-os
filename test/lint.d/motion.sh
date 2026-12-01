#!/bin/bash
# Every motion is a token of the theme's [animation] (ADR 0043): no duration, curve or spring
# written in the shell, the Hyprland config or Settings. The converters (spring.js, motion.rs) are
# the only code that turns a spring into numbers.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

shell='duration: *[0-9]|[0-9] *\* *(Settings|root)\.pace|bounce: *[0-9]|bezierCurve: *\[|Easing\.|(stiffness|damping|mass): *[0-9]'
lua='speed *= *[0-9]|points *= *\{ *\{ *[0-9]|(mass|stiffness|dampening) *= *[0-9]'
rust='"?(stiffness|damping|mass)"? *[:=] *[0-9]'
hits=""
while IFS= read -r file; do
  case $file in
    shell/Commons/spring.js) continue ;;
    shell/*.qml | shell/*.js) pattern=$shell ;;
    rootfs/usr/share/fuze/hypr/*.lua) pattern=$lua ;;
    settings/src/*.rs) pattern=$rust ;;
    *) continue ;;
  esac
  [[ -f $ROOT/$file ]] || continue
  found=$(sed -e '/^#\[cfg(test)\]/,$d' -e 's/Easing\.BezierSpline//g' "$ROOT/$file" | grep -nE "$pattern" | sed "s|^|$file:|") || true
  [[ -n $found ]] && hits+="$found"$'\n'
done < <(repo_files .)

[[ -z $hits ]] || fail "motion value outside themes/ (use a token of [animation])" "$hits"
pass "motion: every duration, curve and spring is a theme token"
