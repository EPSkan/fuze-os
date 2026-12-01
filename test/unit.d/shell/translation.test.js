const test = require("node:test")
const assert = require("node:assert/strict")
const { translate, plural, localizedApps, applicationName } = require("../../../shell/Commons/translation.js")

test("translation interpolates once, preserves secrets and supports reordered parameters", () => {
  assert.equal(translate({ "{first}: {second}": "{second} : {first}" }, "{first}: {second}", { first: "{second}", second: "été" }), "été : {second}")
  assert.equal(translate({}, "{unknown}", {}), "{unknown}")
  assert.equal(translate({}, "Search"), "Search")
  assert.equal(translate({}, "toString"), "toString")
  assert.equal(translate({}, "{toString}", {}), "{toString}")
})

test("French and English plural quantities match the shared Rust loader", () => {
  for (const count of [0, 1, 2, 100]) {
    assert.equal(plural({ "{count} core": { one: "{count} core", other: "{count} cores" } }, { one: ["le", "n", 1] }, "{count} core", "{count} cores", count), `${count} ${count <= 1 ? "core" : "cores"}`)
    assert.equal(plural({}, { one: ["eq", "n", 1] }, "{count} core", "{count} cores", count), `${count} ${count === 1 ? "core" : "cores"}`)
  }
})

test("shared integer plural cases agree across Rust and QML", () => {
  for (const fixture of require("./plural-cases.json")) {
    const forms = Object.fromEntries([...Object.keys(fixture.rules), "other"].map(name => [name, name]))
    for (const [count, expected] of fixture.cases) {
      assert.equal(plural({ one: forms }, fixture.rules, "one", "other", count), expected, fixture.language + ": " + count)
    }
  }
})

test("owned application names follow the interface language and preserve launching", () => {
  let launches = 0
  const [entry] = localizedApps([{ id: "settings", name: "Settings", execute: () => launches++ }], { settings: "Réglages" })
  assert.equal(entry.name, "Réglages")
  entry.execute()
  assert.equal(launches, 1)
  assert.equal(applicationName({}, "toString", "Private name"), "Private name")
})
