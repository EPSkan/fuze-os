const test = require("node:test")
const assert = require("node:assert/strict")
const { glyphs } = require("../../../shell/Commons/glyphs.js")
const fs = require("node:fs")
const path = require("node:path")

test("every literal shell icon has a shared glyph", () => {
  const root = path.resolve(__dirname, "../../../shell")
  for (const file of fs.readdirSync(root, { recursive: true }).filter(file => file.endsWith(".qml"))) {
    const source = fs.readFileSync(path.join(root, file), "utf8")
    for (const [, name] of source.matchAll(/\bicon:\s*"([^"]+)"/g)) {
      assert.ok(glyphs[name], `${file}: missing glyph ${name}`)
    }
  }
})

// Qt's PathSvg reads every number alike: arc flags written together ("0 01-4.8") come out wrong
// and the mark is drawn torn. Read as Qt does, each flag must still be 0 or 1.
test("arc flags are written apart, as Qt reads them", () => {
  for (const [name, glyph] of Object.entries(glyphs)) {
    for (const path of [glyph.d, glyph.f].filter(Boolean)) {
      for (const [, command, args] of path.matchAll(/([aA])([^a-zA-Z]*)/g)) {
        const numbers = args.match(/[-+]?(?:\d*\.\d+|\d+\.?)(?:[eE][-+]?\d+)?/g) ?? []
        assert.equal(numbers.length % 7, 0, `${name}: ${command}${args}`)
        for (let i = 0; i < numbers.length; i += 7) {
          assert.ok(["0", "1"].includes(numbers[i + 3]) && ["0", "1"].includes(numbers[i + 4]), `${name}: ${command}${args}`)
        }
      }
    }
  }
})

// A name given twice: the first is dead code, and the cli's box check only sees the last.
test("each glyph is named once", () => {
  const source = require("node:fs").readFileSync(require.resolve("../../../shell/Commons/glyphs.js"), "utf8")
  const names = [...source.matchAll(/^ {2}"([^"]+)": \{/gm)].map(match => match[1])
  assert.deepEqual(names.filter((name, index) => names.indexOf(name) !== index), [])
})
