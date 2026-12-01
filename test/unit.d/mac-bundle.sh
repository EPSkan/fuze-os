#!/bin/bash
# A moved bundle boots its own VM and keeps its disk across an orderly restart.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

[[ $(uname -s) == Darwin ]] || { skip "mac-bundle: not a Mac"; exit 0; }
app=$ROOT/build/Fuze.app
[[ -f $app/Contents/Resources/vm/base.qcow2 ]] || { skip "mac-bundle: run mac/bundle first"; exit 0; }
tmp=$(mktemp -d /tmp/fuze-bundle.XXXXXX)
trap 'rm -rf "$tmp"' EXIT
cp -cR "$app" "$tmp/Fuze.app"
codesign --verify --deep --strict "$tmp/Fuze.app"
minimum=$(/usr/libexec/PlistBuddy -c 'Print :LSMinimumSystemVersion' "$tmp/Fuze.app/Contents/Info.plist")
[[ $minimum == 26.0 ]] || fail "mac-bundle: the shipped runtime must support macOS 26" "$minimum"
icon=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIconFile' "$tmp/Fuze.app/Contents/Info.plist")
[[ $icon == Fuze.icns && -s $tmp/Fuze.app/Contents/Resources/$icon ]] || fail "mac-bundle: app icon is missing"
iconutil -c iconset "$tmp/Fuze.app/Contents/Resources/$icon" -o "$tmp/Fuze.iconset"
[[ -s $tmp/Fuze.iconset/icon_512x512@2x.png ]] || fail "mac-bundle: app icon has no Retina representation"
for file in "$tmp"/Fuze.app/Contents/MacOS/* "$tmp"/Fuze.app/Contents/Frameworks/*; do
  dependencies=$(otool -L "$file")
  otool -l "$file" | awk '$1 == "minos" && $2 + 0 > 26 { exit 1 }' \
    || fail "mac-bundle: $file requires a newer macOS"
  [[ $dependencies != *"/opt/homebrew/"* && $dependencies != *"$ROOT"* ]] \
    || fail "mac-bundle: $file still depends on the developer's machine" "$dependencies"
done
"$tmp/Fuze.app/Contents/MacOS/qemu-system-aarch64" --version >/dev/null
"$tmp/Fuze.app/Contents/MacOS/qemu-img" check "$tmp/Fuze.app/Contents/Resources/vm/base.qcow2" >/dev/null
FUZE_TEST_APP="$tmp/Fuze.app" swift test --package-path "$ROOT/mac" --filter standaloneBootsAndRestartsFromItsBundledImage \
  >"$ROOT/build/standalone-test.log" 2>&1 || {
    [[ ! -f $tmp/personal/qemu.log ]] || cat "$tmp/personal/qemu.log" >&2
    [[ ! -f $tmp/personal/serial.log ]] || cp "$tmp/personal/serial.log" "$ROOT/build/standalone-serial.log"
    [[ ! -f $tmp/standalone.png ]] || cp "$tmp/standalone.png" "$ROOT/build/standalone.png"
    fail "mac-bundle: boot and orderly restart" "$(cat "$ROOT/build/standalone-test.log")"
  }
cp "$tmp/standalone.png" "$ROOT/build/standalone.png"
for shot in "$tmp"/boot-*.png; do
  [[ ! -f $shot ]] || cp "$shot" "$ROOT/build/"
done
pass "mac-bundle: moved app boots, uses IOSurface, rejects a second owner, shuts down and retains its disk"
