#!/bin/bash
# Every screen gets a wallpaper layer: the 3-le-pc picture by default, its side for each mode.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

# The picture is the default wallpaper: set aside the user's appearance choices for the test.
saved=$(vm 'cat ~/.config/fuze/appearance.toml 2>/dev/null' || true)
# What `fuze config` tells after a change to the appearance domain.
reload='hyprctl reload >/dev/null; fuze-shell ipc call settings reload >/dev/null; fuze appearance'
restore() {
  if [[ -n $saved ]]; then
    vm 'cat > ~/.config/fuze/appearance.toml' <<<"$saved"
  else
    vm 'rm -f ~/.config/fuze/appearance.toml'
  fi
  vm "$reload"
}
trap restore EXIT
vm "rm -f ~/.config/fuze/appearance.toml; $reload"

layers="hyprctl layers -j | jq '[.[] | .levels[] | .[] | select(.namespace == \"fuze-wallpaper\")] | length'"
wait_for "$(vm 'hyprctl monitors -j | jq length')" "$layers" || fail "wallpaper: not one wallpaper per screen"

# The screen centre against the same part of the picture, cropped as "fill" crops it: "1" when
# their mean colors agree. The two sides of 3-le-pc differ there by far more (gold rays against dark red ones).
shows() {
  "$ROOT/tools/vm" shot "$ROOT/build/wallpaper-test.png" >/dev/null
  python3 - "$ROOT/build/wallpaper-test.png" "$ROOT/rootfs/usr/share/fuze/wallpapers/3-le-pc/$1.jpg" <<'PY'
import sys
from PIL import Image, ImageStat
shot = Image.open(sys.argv[1]).convert("RGB")
picture = Image.open(sys.argv[2]).convert("RGB")
w, h = shot.size
pw, ph = picture.size
scale = max(w / pw, h / ph)
a, b = w // 8, h // 16
seen = ImageStat.Stat(shot.crop((w // 2 - a, h // 2 - b, w // 2 + a, h // 2 + b))).mean
meant = ImageStat.Stat(picture.crop((round(pw / 2 - a / scale), round(ph / 2 - b / scale),
                                     round(pw / 2 + a / scale), round(ph / 2 + b / scale)))).mean
print(int(max(abs(x - y) for x, y in zip(seen, meant)) < 20))
PY
}

vm 'hyprctl dispatch "hl.dsp.focus({ workspace = 7 })" >/dev/null'
(( $(shows dark) )) || fail "wallpaper: not the dark side of 3-le-pc in dark mode"
vm 'fuze config set appearance.mode light'
sleep 2
(( $(shows light) )) || fail "wallpaper: not the light side of 3-le-pc in light mode"
pass "wallpaper: 3-le-pc on every screen, its side for each mode"

# A new picture crossfades over the old: slowed tenfold, some moment shows a blend of the two
# sides at the screen centre, neither one nor the other.
saved_theme=$(vm 'cat ~/.config/fuze/theme.toml 2>/dev/null' || true)
trap 'restore; if [[ -n $saved_theme ]]; then vm "cat > ~/.config/fuze/theme.toml" <<<"$saved_theme"; else vm "rm -f ~/.config/fuze/theme.toml"; fi; vm "$reload"' EXIT
vm 'fuze config set theme.animation.pace 10'
blends() {
  "$ROOT/tools/vm" shot "$ROOT/build/wallpaper-test.png" >/dev/null
  python3 - "$ROOT/build/wallpaper-test.png" "$ROOT/rootfs/usr/share/fuze/wallpapers/3-le-pc" <<'PY'
import sys
from PIL import Image, ImageStat
shot = Image.open(sys.argv[1]).convert("RGB")
w, h = shot.size
a, b = w // 8, h // 16
seen = ImageStat.Stat(shot.crop((w // 2 - a, h // 2 - b, w // 2 + a, h // 2 + b))).mean
sides = []
for side in ("dark", "light"):
    picture = Image.open(f"{sys.argv[2]}/{side}.jpg").convert("RGB")
    pw, ph = picture.size
    scale = max(w / pw, h / ph)
    sides.append(ImageStat.Stat(picture.crop((round(pw / 2 - a / scale), round(ph / 2 - b / scale),
                                              round(pw / 2 + a / scale), round(ph / 2 + b / scale)))).mean)
apart = all(max(abs(x - y) for x, y in zip(seen, side)) >= 20 for side in sides)
inside = all(min(d, l) - 20 <= x <= max(d, l) + 20 for x, d, l in zip(seen, *sides))
print(int(apart and inside))
PY
}
vm 'fuze config set appearance.mode dark'
blended=0
for _ in 1 2 3 4 5 6 7 8; do
  (( blended = $(blends) )) && break
done
(( blended )) || fail "wallpaper: the picture changed at once, without a crossfade"
# Changed again before the crossfade ends, it settles on the last picture.
sleep 5
vm 'fuze config set appearance.mode light; fuze config set appearance.mode dark'
sleep 6
(( $(shows dark) )) || fail "wallpaper: changed during a crossfade, the desktop lost its picture"
pass "wallpaper: a new picture crossfades over the old one, even one changed midway"
