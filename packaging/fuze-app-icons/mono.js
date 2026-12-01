// The monochrome app icons, computed once when the package is built: the shell never filters at
// run time, a cost VirGL would pay on every frame. Node and its zlib only, no image library.
// Usage: node mono.js <folder> [#rrggbb], rewrites every SVG of the folder in place (links are left
// alone): in gray, or with a color from black through it up to white (Fuze's red, ADR 0064).
const fs = require("node:fs")
const path = require("node:path")
const zlib = require("node:zlib")

const NAMED = {
  gold: [255, 215, 0], gray: [128, 128, 128], maroon: [128, 0, 0], purple: [128, 0, 128],
  red: [255, 0, 0], silver: [192, 192, 192], teal: [0, 128, 128],
}
const KEPT = new Set(["none", "currentColor", "transparent", "inherit"])
const COLOR = /\b(fill|stroke|stop-color|flood-color|lighting-color|color)(\s*=\s*["']\s*|\s*:\s*)(#[0-9a-fA-F]{3,8}\b|rgba?\([^)]*\)|url\([^)]*\)|[A-Za-z]+)/g
const SIGNATURE = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10])

// Rec. 709 luminance, then the tinted curve through (0, 0.10), (0.5, 0.35) and (1, 1): dark tiles
// stay visible on the black Dock and light ones do not glare (#142). Bytes in, a byte out.
function gray(r, g, b) {
  const l = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255
  return Math.round(255 * (l < 0.5 ? 0.1 + l * 0.5 : 0.35 + (l - 0.5) * 1.3))
}

// A gray level on the ramp from black through `color` (#rrggbb) to white: the curve's middle lands
// on the color itself.
function tint(level, color) {
  const base = [1, 3, 5].map(i => parseInt(color.slice(i, i + 2), 16)), t = level / 255
  return base.map(c => Math.round(t < 0.5 ? c * t / 0.5 : c + (255 - c) * (t - 0.5) / 0.5))
}

// What a gray level becomes: itself on all three channels, or its place on the ramp.
function paint(level, color) {
  return color ? tint(level, color) : [level, level, level]
}

function hex(rgb) {
  return `#${rgb.map(v => v.toString(16).padStart(2, "0")).join("")}`
}

function recolor(value, color) {
  if (KEPT.has(value) || value.startsWith("url(")) return value
  const named = NAMED[value.toLowerCase()]
  if (named) return hex(paint(gray(...named), color))
  let digits = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(value)?.[1]
  if (digits) {
    if (digits.length === 3) digits = [...digits].map(d => d + d).join("")
    return hex(paint(gray(...[0, 2, 4].map(i => parseInt(digits.slice(i, i + 2), 16))), color))
  }
  const rgb = /^rgba?\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*(,\s*[\d.]+\s*)?\)$/.exec(value)
  if (rgb) {
    const v = paint(gray(+rgb[1], +rgb[2], +rgb[3]), color).join(",")
    return rgb[4] ? `rgba(${v}${rgb[4].trim()})` : `rgb(${v})`
  }
  throw new Error(`unknown color ${value}`)
}

// A matrix whose color rows take nothing from the source paints a flat color, a shadow or a glow.
function matrix(values, color) {
  const v = values.trim().split(/[\s,]+/).map(Number)
  if (v.length !== 20 || [0, 5, 10].some(row => v.slice(row, row + 4).some(x => x !== 0))) return values
  const [r, g, b] = paint(gray(v[4] * 255, v[9] * 255, v[14] * 255), color).map(c => +(c / 255).toFixed(6))
  v[4] = r
  v[9] = g
  v[14] = b
  return v.join(" ")
}

function chunk(type, data) {
  const body = Buffer.concat([Buffer.from(type, "latin1"), data])
  const out = Buffer.alloc(body.length + 8)
  out.writeUInt32BE(data.length)
  body.copy(out, 4)
  out.writeUInt32BE(zlib.crc32(body), body.length + 4)
  return out
}

function chunks(png) {
  if (!png.subarray(0, 8).equals(SIGNATURE)) throw new Error("not a PNG")
  const list = []
  for (let at = 8; at < png.length;) {
    const length = png.readUInt32BE(at)
    list.push({ type: png.toString("latin1", at + 4, at + 8), data: png.subarray(at + 8, at + 8 + length) })
    at += length + 12
  }
  return list
}

function paeth(a, b, c) {
  const p = a + b - c, pa = Math.abs(p - a), pb = Math.abs(p - b), pc = Math.abs(p - c)
  return pa <= pb && pa <= pc ? a : pb <= pc ? b : c
}

// Rows of `stride` bytes, `bpp` per pixel, with the filter type byte PNG puts before each.
function unfilter(data, height, stride, bpp) {
  const out = Buffer.alloc(height * stride)
  for (let y = 0; y < height; y++) {
    const type = data[y * (stride + 1)], row = y * stride
    for (let x = 0; x < stride; x++) {
      const raw = data[y * (stride + 1) + 1 + x]
      const a = x >= bpp ? out[row + x - bpp] : 0, b = y ? out[row - stride + x] : 0
      const c = x >= bpp && y ? out[row - stride + x - bpp] : 0
      out[row + x] = raw + [0, a, b, (a + b) >> 1, paeth(a, b, c)][type]
    }
  }
  return out
}

// Each row with the filter that leaves the smallest sum, the heuristic libpng uses.
function filter(pixels, height, stride, bpp) {
  const out = Buffer.alloc(height * (stride + 1)), trial = Buffer.alloc(stride)
  for (let y = 0; y < height; y++) {
    let best = Infinity, row = y * stride
    for (let type = 0; type < 5; type++) {
      let sum = 0
      for (let x = 0; x < stride; x++) {
        const a = x >= bpp ? pixels[row + x - bpp] : 0, b = y ? pixels[row - stride + x] : 0
        const c = x >= bpp && y ? pixels[row - stride + x - bpp] : 0
        trial[x] = pixels[row + x] - [0, a, b, (a + b) >> 1, paeth(a, b, c)][type]
        sum += trial[x] < 128 ? trial[x] : 256 - trial[x]
      }
      if (sum < best) {
        best = sum
        out[y * (stride + 1)] = type
        trial.copy(out, y * (stride + 1) + 1)
      }
    }
  }
  return out
}

// RGBA becomes gray and alpha, half the pixels to store, or stays RGBA on the ramp; a palette
// only has its colors changed.
function png(input, color) {
  const list = chunks(input)
  const header = list[0].data
  const [width, height, depth, type, interlace] =
    [header.readUInt32BE(0), header.readUInt32BE(4), header[8], header[9], header[12]]
  if (type === 3) {
    return Buffer.concat([SIGNATURE, ...list.map(({ type, data }) => {
      if (type !== "PLTE") return chunk(type, data)
      const palette = Buffer.from(data)
      for (let i = 0; i < palette.length; i += 3) palette.set(paint(gray(palette[i], palette[i + 1], palette[i + 2]), color), i)
      return chunk(type, palette)
    })])
  }
  if (type !== 6 || depth !== 8 || interlace) throw new Error(`PNG type ${type}, depth ${depth}, interlace ${interlace}`)
  const rgba = unfilter(zlib.inflateSync(Buffer.concat(list.filter(c => c.type === "IDAT").map(c => c.data))), height, width * 4, 4)
  const bpp = color ? 4 : 2, out = Buffer.alloc(width * height * bpp)
  for (let i = 0, o = 0; i < rgba.length; i += 4, o += bpp) {
    const level = gray(rgba[i], rgba[i + 1], rgba[i + 2])
    if (color) out.set(tint(level, color), o)
    else out[o] = level
    out[o + bpp - 1] = rgba[i + 3]
  }
  const ihdr = Buffer.from(header)
  ihdr[9] = color ? 6 : 4
  return Buffer.concat([SIGNATURE, chunk("IHDR", ihdr),
    chunk("IDAT", zlib.deflateSync(filter(out, height, width * bpp, bpp), { level: 9 })), chunk("IEND", Buffer.alloc(0))])
}

function svg(text, color) {
  return text
    .replace(COLOR, (_, property, between, value) => property + between + recolor(value, color))
    .replace(/(<feColorMatrix\b[^>]*\bvalues=")([^"]*)"/g, (_, start, values) => `${start}${matrix(values, color)}"`)
    .replace(/data:image\/png;base64,\s*([A-Za-z0-9+/=\s]+)/g,
      (_, data) => `data:image/png;base64,${png(Buffer.from(data.replace(/\s/g, ""), "base64"), color).toString("base64")}`)
    // A shape that names no fill is painted black, which the curve lifts too. Last, so the
    // colors above do not filter it twice.
    .replace(/<svg\b(?![^>]*\sfill\s*=)/, `<svg fill="${hex(paint(gray(0, 0, 0), color))}"`)
}

if (require.main === module) {
  const [folder, color] = process.argv.slice(2)
  if (color !== undefined && !/^#[0-9a-f]{6}$/i.test(color)) throw new Error(`not a #rrggbb color: ${color}`)
  for (const name of fs.readdirSync(folder)) {
    const file = path.join(folder, name)
    if (!name.endsWith(".svg") || fs.lstatSync(file).isSymbolicLink()) continue
    try {
      fs.writeFileSync(file, svg(fs.readFileSync(file, "utf8"), color))
    } catch (error) {
      throw new Error(`${name}: ${error.message}`)
    }
  }
} else {
  module.exports = { gray, tint, png, svg, chunks, unfilter }
}
