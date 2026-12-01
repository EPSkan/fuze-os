const test = require("node:test")
const assert = require("node:assert/strict")
const clock = require("../../../shell/Commons/clock.js")

test("24-hour clock pads the hours, 12-hour clock counts from 12", () => {
  assert.equal(clock.time(9, 5, "24h"), "09:05")
  assert.equal(clock.time(0, 0, "24h"), "00:00")
  assert.equal(clock.time(14, 30, "12h"), "2:30")
  assert.equal(clock.time(0, 7, "12h"), "12:07")
  assert.equal(clock.time(12, 0, "12h"), "12:00")
})

test("only the 12-hour clock says AM or PM", () => {
  assert.equal(clock.meridiem(9, "12h"), "AM")
  assert.equal(clock.meridiem(12, "12h"), "PM")
  assert.equal(clock.meridiem(23, "24h"), "")
})
