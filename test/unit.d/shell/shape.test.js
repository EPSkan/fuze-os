const test = require("node:test")
const assert = require("node:assert/strict")
const shape = require("../../../shell/Commons/shape.js")

test("the shape is a capsule on one line and takes the large corner over half a line", () => {
  assert.equal(shape.radius(34, 34, 14), 17)
  assert.equal(shape.radius(20, 34, 14), 10)
  assert.equal(shape.radius(34 + 8.5, 34, 14), 15.5)
  assert.equal(shape.radius(51, 34, 14), 14)
  assert.equal(shape.radius(400, 34, 14), 14)
})
