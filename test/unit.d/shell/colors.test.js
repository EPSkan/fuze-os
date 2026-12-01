const test = require("node:test")
const assert = require("node:assert/strict")
const { mix } = require("../../../shell/Commons/colors.js")

test("a color between two theme colors blends every channel, alpha included", () => {
  assert.equal(mix("#ff000000", "#80ffffff", 0), "#ff000000")
  assert.equal(mix("#ff000000", "#80ffffff", 0.5), "#c0808080")
  assert.equal(mix("#ff000000", "#80ffffff", 1), "#80ffffff")
})
