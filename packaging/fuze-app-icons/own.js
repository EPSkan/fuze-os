// Fuze's own app drawings, put among the MacTahoe ones before they are filtered (ADR 0065):
// Settings is the F in paper on the brand red, Files is Didier's face, each tile with its rim. Shapes, rects and
// transforms only: the shell draws them with Qt SVG, which has no nested <svg> nor clip paths.
// Usage: node own.js <theme.toml> <brand folder> <folder>
const fs = require("node:fs")
const path = require("node:path")

// A value of the theme by its table and key, as written in theme.toml.
function token(theme, table, key) {
  const section = theme.split(/^\[/m).find(part => part.startsWith(`${table}]`))
  const value = section && new RegExp(`^${key} = "?([^"\\n]+)"?$`, "m").exec(section)?.[1]
  if (value === undefined) throw new Error(`no ${table}.${key} in the theme`)
  return value
}

function round(value) {
  return +value.toFixed(4)
}

function drawings(theme, head, didier) {
  const grid = key => +token(theme, "brand.pack_icon", key)
  const [canvas, tile, radius, height, rim] = ["canvas", "tile", "radius", "head_height", "rim"].map(grid)
  const brand = key => token(theme, "brand", key)
  const inset = round((canvas - tile) / 2)
  const open = `<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 ${canvas} ${canvas}">`
  const rect = (at, size, corner, fill) =>
    `<rect x="${round(at)}" y="${round(at)}" width="${round(size)}" height="${round(size)}" rx="${round(corner)}" fill="${fill}"/>`
  const edge = token(theme, "brand.pack_icon", "rim_color")
  const square = fill => rect(inset, tile, radius, edge) + rect(inset + rim, tile - 2 * rim, radius - rim, fill)

  const [x, y, w, h] = /viewBox="([^"]+)"/.exec(head)[1].split(" ").map(Number)
  const scale = height / h, left = (canvas - w * scale) / 2, top = (canvas - height) / 2
  const f = /\sd="([^"]+)"/.exec(head)[1]
  const settings = `${open}${square(brand("red"))}<path fill="${brand("paper")}" fill-rule="evenodd" ` +
    `transform="translate(${round(left - x * scale)} ${round(top - y * scale)}) scale(${round(scale)})" d="${f}"/></svg>\n`

  // Didier's face is a square already: its background becomes the rounded tile, its cells sit
  // within the rim and clear of the corners.
  const face = /<rect width="8" height="8" fill="(#[0-9a-f]{6})"\/>/.exec(didier)[1]
  const cells = didier.replace(/^.*?<rect width="8" height="8"[^>]*\/>/s, "").replace(/<\/svg>\s*$/, "")
  const files = `${open}${square(face)}<g transform="translate(${round(inset + rim)} ${round(inset + rim)}) scale(${round((tile - 2 * rim) / 8)})">${cells}</g></svg>\n`
  return { "be.fuze.Settings.svg": settings, "system-file-manager.svg": files }
}

if (require.main === module) {
  const [themeFile, brand, folder] = process.argv.slice(2)
  const made = drawings(fs.readFileSync(themeFile, "utf8"),
    fs.readFileSync(path.join(brand, "fuze-head.svg"), "utf8"), fs.readFileSync(path.join(brand, "didier.svg"), "utf8"))
  for (const [name, svg] of Object.entries(made)) {
    fs.rmSync(path.join(folder, name), { force: true })
    fs.writeFileSync(path.join(folder, name), svg)
  }
} else {
  module.exports = { token, drawings }
}
