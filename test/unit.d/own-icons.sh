#!/bin/bash
# Files and Settings get Fuze's drawings on the pack's grid, from the theme and the brand sources,
# in shapes Qt SVG draws.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools node

output=$(node - "$ROOT/packaging/fuze-app-icons/own.js" "$ROOT" <<'JS' 2>&1
const assert = require("node:assert")
const fs = require("node:fs")
const { token, drawings } = require(process.argv[2])
const root = process.argv[3]
const theme = fs.readFileSync(`${root}/themes/fuze/theme.toml`, "utf8")
const brand = name => fs.readFileSync(`${root}/rootfs/usr/share/fuze/brand/${name}`, "utf8")
const made = drawings(theme, brand("fuze-head.svg"), brand("didier.svg"))

assert.deepStrictEqual(Object.keys(made).sort(), ["be.fuze.Settings.svg", "system-file-manager.svg"])
const rim = `<rect x="1.058" y="1.058" width="14.817" height="14.817" rx="3.44" fill="${token(theme, "brand.pack_icon", "rim_color")}"/>`
const tile = '<rect x="1.588" y="1.588" width="13.757" height="13.757" rx="2.91"'
assert.ok(made["be.fuze.Settings.svg"].includes(`${rim}${tile} fill="${token(theme, "brand", "red")}"/>`))
assert.ok(made["be.fuze.Settings.svg"].includes(`<path fill="${token(theme, "brand", "paper")}"`))
assert.ok(made["system-file-manager.svg"].includes(`${rim}${tile} fill="#14101c"/>`))
assert.ok(made["system-file-manager.svg"].includes('<g transform="translate(1.588 1.588) scale(1.7196)">'), "Didier within the rim")
assert.ok(made["system-file-manager.svg"].includes('<g fill="#ff8a1e">'), "Didier's eyes")
assert.ok(!made["system-file-manager.svg"].includes('width="8" height="8"'), "Didier's square corners")
for (const svg of Object.values(made)) {
  assert.strictEqual(svg.match(/<svg\b/g).length, 1, "nested svg")
  assert.ok(!/clip-?path/i.test(svg), "clip path")
}
assert.throws(() => token("[brand]\nred = \"#000000\"\n", "brand", "paper"))
JS
) || fail "own icons: Files or Settings drawn wrong" "$output"
pass "own icons: Settings is the F on the brand red, Files is Didier, rimmed on the pack's grid, without nested svg nor clip paths"
