#!/bin/bash
# The monochrome and Fuze app icons follow the tinted curve on known colors, in the SVG and in its images.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools node

output=$(node - "$ROOT/packaging/fuze-app-icons/mono.js" <<'JS' 2>&1
const assert = require("node:assert")
const zlib = require("node:zlib")
const { gray, tint, png, svg, chunks, unfilter } = require(process.argv[2])

const chunk = (type, data) => {
  const body = Buffer.concat([Buffer.from(type), data]), length = Buffer.alloc(4), crc = Buffer.alloc(4)
  length.writeUInt32BE(data.length)
  crc.writeUInt32BE(zlib.crc32(body))
  return Buffer.concat([length, body, crc])
}
const image = (type, pixels, ...extra) => {
  const header = Buffer.alloc(13)
  header.writeUInt32BE(pixels.length / (type === 6 ? 4 : 1), 0)
  header.writeUInt32BE(1, 4)
  header.set([8, type], 8)
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", header), ...extra,
    chunk("IDAT", zlib.deflateSync(Buffer.concat([Buffer.from([0]), Buffer.from(pixels)]))), chunk("IEND", Buffer.alloc(0))])
}

// Black lifted to 0.10, middle gray just above 0.35, white kept, red by its luminance.
assert.deepStrictEqual([gray(0, 0, 0), gray(128, 128, 128), gray(255, 255, 255), gray(255, 0, 0)], [26, 90, 255, 53])

const rgba = image(6, [0, 0, 0, 255, 128, 128, 128, 128, 255, 255, 255, 0, 255, 0, 0, 255])
const drawing = svg(`<svg viewBox="0 0 4 1"><rect fill="#000"/><stop style="stop-color:#808080;stop-opacity:1"/>` +
  `<path stroke="#FFFFFF" fill="url(#a)"/><feFlood flood-color="rgba(255,0,0,0.3)"/>` +
  `<image xlink:href="data:image/png;base64, ${rgba.toString("base64")}"/></svg>`)
assert.match(drawing, /^<svg fill="#1a1a1a" viewBox/)
for (const part of ['fill="#1a1a1a"/>', "stop-color:#5a5a5a;", 'stroke="#ffffff" fill="url(#a)"', 'flood-color="rgba(53,53,53,0.3)"'])
  assert.ok(drawing.includes(part), part)

const filtered = Buffer.from(/base64,([^"]+)/.exec(drawing)[1], "base64")
const [header, ...rest] = chunks(filtered)
assert.strictEqual(header.data[9], 4)
const data = zlib.inflateSync(Buffer.concat(rest.filter(c => c.type === "IDAT").map(c => c.data)))
assert.deepStrictEqual([...unfilter(data, 1, 8, 2)], [26, 255, 90, 128, 255, 0, 53, 255])

const palette = chunks(png(image(3, [0], chunk("PLTE", Buffer.from([255, 0, 0, 0, 0, 0])))))
assert.deepStrictEqual([...palette.find(c => c.type === "PLTE").data], [53, 53, 53, 26, 26, 26])

// Fuze's tint: the same curve, from black through the brand red up to white.
const red = "#d31201"
assert.deepStrictEqual([tint(26, red), tint(128, red), tint(255, red)], [[43, 4, 0], [211, 19, 2], [255, 255, 255]])
const tinted = svg(`<svg viewBox="0 0 4 1"><rect fill="#808080"/>` +
  `<image xlink:href="data:image/png;base64, ${rgba.toString("base64")}"/></svg>`, red)
assert.match(tinted, /^<svg fill="#2b0400" viewBox/)
assert.ok(tinted.includes('fill="#950d01"'), tinted.slice(0, 80))
const [tintedHeader, ...tintedRest] = chunks(Buffer.from(/base64,([^"]+)/.exec(tinted)[1], "base64"))
assert.strictEqual(tintedHeader.data[9], 6)
const pixels = unfilter(zlib.inflateSync(Buffer.concat(tintedRest.filter(c => c.type === "IDAT").map(c => c.data))), 1, 16, 4)
assert.deepStrictEqual([...pixels], [43, 4, 0, 255, 149, 13, 1, 128, 255, 255, 255, 0, 88, 7, 0, 255])
JS
) || fail "mono icons: the curve or the images are off" "$output"
pass "mono icons: black, middle gray, white and an embedded image follow the curve, in gray and in Fuze red"
