const test = require("node:test")
const assert = require("node:assert/strict")
const { callParameters, parseCatalog, extract, unwrapped, validate } = require("../i18n.js")

test("catalog changes refuse missing, dead and malformed entries and renamed parameters", () => {
  const used = new Set(["Open {file}"])
  assert.deepEqual(validate({ "Open {file}": "Ouvrir {file}" }, used), [])
  assert.match(validate({}, used).join(), /missing/)
  assert.match(validate({ "Open {file}": "Ouvrir {path}", dead: "mort" }, used).join(), /unused.*parameters|parameters.*unused/)
  assert.match(validate({ "Open {file}": 42 }, used).join(), /invalid value/)
})

test("sources include multiline calls and plural forms but exclude comments and tests", () => {
  assert.deepEqual(extract('// tr("dead")\ntrf!(\n"Open {file}", file = file); trn("one", "many", count); #[cfg(test)] tr("test")'), ["Open {file}", "one"])
  assert.deepEqual(extract('tr "Packages"\n# tr "dead"', true), ["Packages"])
  assert.deepEqual(extract('tr("one"); trn("core", "cores", count)', false, false), ["one"])
})

test("displayed literals and new untranslated errors are refused", () => {
  assert.deepEqual(unwrapped('Err("forgotten".into()); row.title("Title"); text: "Hello"'), ["forgotten", "Title", "Hello"])
  assert.deepEqual(unwrapped('Err(tr("translated")); row.title(tr("Title")); text: I18n.tr("Hello")'), [])
})

test("duplicate catalog keys cannot hide a translation or metadata rule", () => {
  assert.throws(() => parseCatalog('{"Search":"a","Search":"b"}'), /duplicate key/)
  assert.throws(() => parseCatalog('{"$meta":{"code":"fr","code":"en"}}'), /duplicate key/)
  assert.deepEqual(parseCatalog('{"a":{"name":"a"},"b":{"name":"b"}}'), { a: { name: "a" }, b: { name: "b" } })
})

test("interpolation calls provide exactly their named parameters", () => {
  assert.deepEqual(callParameters('trf!("Open {file}", path = value)'), ["Open {file}"])
  assert.deepEqual(callParameters('trf!("Open {file}", file = format!("{}", value))'), [])
  assert.deepEqual(callParameters('I18n.tr("{level}%", { level: Math.round(value * 100) })', true), [])
  assert.deepEqual(callParameters('I18n.tr("{level}%", { volume: value })', true), ["{level}%"])
  assert.deepEqual(callParameters('I18n.tr("{level}%", { level: JSON.stringify({ volume: value }) })', true), [])
})
