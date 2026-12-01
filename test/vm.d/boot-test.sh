#!/bin/bash
# Booting shows the Fuze splash and never a screen of console text, up to the desktop.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/lib.sh"

frames=$(mktemp -d)
trap 'rm -rf "$frames"' EXIT

vm 'sudo systemctl reboot' || true
for second in $(seq 1 45); do
  "$ROOT/tools/vm" screendump "$frames/$(printf '%02d' "$second").png" 2>/dev/null || true
  sleep 1
done
wait_for active 'systemctl --user is-active fuze-shell' 120 || fail "boot: the desktop did not come back"

# Per frame: is it the splash (logo in the middle, black around), and is there text on the left
# half below the bar (where console lines would be, and where neither splash nor desktop draw)?
verdict=$(python3 - "$frames" <<'PY'
import glob, sys
from PIL import Image
splash = text = 0
booting = False
for path in sorted(glob.glob(sys.argv[1] + "/*.png")):
    image = Image.open(path).convert("L")
    w, h = image.size
    # The first frames can still be the desktop being shut down (bar lit at the top): the boot
    # starts with the first frame where the bar is gone.
    if not booting:
        if max(image.crop((0, 0, w, h // 10)).tobytes()) > 150:
            continue
        booting = True
    middle = image.crop((w // 3, h // 3, 2 * w // 3, 2 * h // 3)).tobytes()
    left = image.crop((0, h // 8, w // 4, 7 * h // 8)).tobytes()
    top = image.crop((0, 0, w, h // 10)).tobytes()
    # The bar lit again: the desktop is up, the boot is over (its wallpaper is no console text).
    if max(top) > 150:
        break
    # The splash is the logo alone: the desktop's bar lights the top edge.
    if max(middle) > 200 and max(left) < 60 and max(top) < 60:
        splash += 1
    if sum(1 for value in left if value > 150) > 200:
        text += 1
print(splash, text)
PY
)
read -r splash text <<<"$verdict"
(( splash > 0 )) || fail "boot: the splash never showed"
if (( text > 0 )); then
  rm -rf "$ROOT/build/boot-test" && cp -r "$frames" "$ROOT/build/boot-test"
  fail "boot: $text frames show text where only black belongs (frames kept in build/boot-test)"
fi
pass "boot: splash shown, no console text ($splash splash frames)"
