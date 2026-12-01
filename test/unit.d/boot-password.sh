#!/bin/bash
# The boot screen scales with each screen, and an empty disk-password prompt remains visible on every screen.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools cargo node rsvg-convert
build_fuze
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
"$ROOT/packaging/stage" "$scratch" "$CARGO_TARGET_DIR/debug/fuze"
node - "$scratch/usr/share/plymouth/themes/fuze" <<'JS'
const fs = require('node:fs');
const vm = require('node:vm');
const assert = require('node:assert/strict');
const folder = process.argv[2];
const displays = [{ width: 1280, height: 800 }];
function Image(name) {
  const bytes = fs.readFileSync(`${folder}/${name}`);
  return {
    GetWidth: () => bytes.readUInt32BE(16),
    GetHeight: () => bytes.readUInt32BE(20),
    Scale(width, height) { return { GetWidth: () => width, GetHeight: () => height }; },
  };
}
function Sprite(image) {
  return {
    image, opacity: 1,
    SetImage(value) { this.image = value; },
    SetOpacity(value) { this.opacity = value; },
    SetPosition(x, y) { this.x = x; this.y = y; },
  };
}
const context = {
  head: {}, still: {}, bullet: {}, field: {},
  global: { screens: [], frames: [] }, Image, Sprite,
  Math: Object.assign(Object.create(Math), { Int: Math.trunc }),
  Window: {
    SetBackgroundTopColor() {}, SetBackgroundBottomColor() {}, SetX() {}, SetY() {},
    GetWidth: i => displays[i]?.width || 0, GetHeight: i => displays[i]?.height || 0,
  },
  Plymouth: {
    SetRefreshRate() {},
    SetRefreshFunction(callback) { this.refresh = callback; },
    SetDisplayHotplugFunction(callback) { this.hotplug = callback; },
    SetDisplayPasswordFunction(callback) { this.password = callback; },
    SetDisplayNormalFunction(callback) { this.normal = callback; },
  },
};
// Plymouth creates nested associative containers automatically.
const script = fs.readFileSync(`${folder}/fuze.script`, 'utf8')
  .replace(/^\s*#.*$/gm, '')
  .replace(/\bfun\b/g, 'function')
  .replace('if (!global.screens[i]) {', 'if (!global.screens[i]) { global.screens[i] = { bullets: [], frames: [] };');
vm.runInNewContext(script, context);
assert.equal(context.global.screens[0].field.opacity, 0);
context.Plymouth.password('', 0);
assert.equal(context.global.screens[0].field.opacity, 1);
displays.push({ width: 1920, height: 1080 });
context.Plymouth.hotplug();
assert.equal(context.global.screens[1].field.opacity, 1);
// The logo and the spinner take the same share of each screen's height, the logo above the spinner.
const [small, large] = context.global.screens;
assert(large.head.image.GetHeight() > small.head.image.GetHeight());
assert(Math.abs(large.head.image.GetHeight() / 1080 - small.head.image.GetHeight() / 800) < 0.01);
assert(large.head.y + large.head.image.GetHeight() < large.spinner.y && large.spinner.y < 1080);
context.Plymouth.password('', 100);
for (const screen of context.global.screens) {
  const visible = screen.bullets.filter(b => b.opacity);
  assert(visible.length > 0 && visible.length < 100);
  for (const bullet of visible) {
    assert(bullet.x >= screen.field.x);
    assert(bullet.x + bullet.image.GetWidth() <= screen.field.x + screen.field.image.GetWidth());
  }
}
context.Plymouth.normal();
assert(context.global.screens.every(s => !s.field.opacity && s.bullets.every(b => !b.opacity)));
JS
pass "boot screen: logo and spinner follow each screen's height; boot password: empty field visible, hotplug preserved, long secrets fit and normal boot hides the field"
