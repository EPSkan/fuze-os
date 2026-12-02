const test = require("node:test")
const assert = require("node:assert/strict")
const { places, keep, outline } = require("../../../shell/Island/workspaces.js")

test("workspace N is always the Nth place, empty ones included", () => {
  // Windows on 2, 5 and 6: Hyprland dropped the empty 1, 3 and 4.
  assert.deepEqual(places([6, 2, 5], 0), [1, 2, 3, 4, 5, 6])
  assert.deepEqual(places([12], 10), [11, 12])
  assert.deepEqual(places([], 0), [])
})

test("workspaces handed over by another screen follow, by id", () => {
  assert.deepEqual(places([22, 1, 18], 0), [1, 18, 22])
  assert.deepEqual(places([18, 20], 0), [18, 20])
})

test("places just gone stay where they were until they have shrunk away", () => {
  assert.deepEqual(keep([1, 2, 3, 4], [1, 2]), [1, 2, 3, 4])
  assert.deepEqual(keep([1, 2, 3, 18], [1, 3, 18]), [1, 2, 3, 18])
  assert.deepEqual(keep([1, 2, 3], [1, 2, 3, 4]), [1, 2, 3, 4])
  assert.deepEqual(keep([2, 3], [1, 2]), [1, 2, 3])
  assert.deepEqual(keep([], [1]), [1])
})

test("a window's outline in its desk's thumbnail keeps its place and never leaves it", () => {
  const monitor = { x: 1920, y: 0, width: 1920, height: 1080 }
  assert.deepEqual(outline({ x: 1920, y: 0, width: 960, height: 1080 }, monitor, 96), { x: 0, y: 0, width: 48, height: 54 })
  assert.deepEqual(outline({ x: 3740, y: 980, width: 400, height: 400 }, monitor, 96), { x: 91, y: 49, width: 5, height: 5 })
  assert.deepEqual(outline({ x: 1900, y: -20, width: 100, height: 100 }, monitor, 96), { x: 0, y: 0, width: 4, height: 4 })
})
