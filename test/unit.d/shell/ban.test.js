const test = require("node:test")
const assert = require("node:assert/strict")
const ban = require("../../../shell/AdminSeries/ban.js")

const conf = "# deny = 3\ndeny = 10\nunlock_time = 120\n"
const tally = times => `elio:\nWhen                Type  Source                                           Valid\n${times.map(t => `2026-12-02 ${t} SVC   fuze-lock                                          V`).join("\n")}\n`
const at = time => new Date(`2026-12-02T${time}`).getTime() / 1000
const ten = ["11:40:00", "11:40:05", "11:40:10", "11:40:15", "11:40:20", "11:40:25", "11:40:30", "11:40:35", "11:40:40", "11:40:50"]

test("the rules are faillock.conf's, pam_faillock's defaults where it is silent", () => {
  assert.deepEqual(ban.rules(conf), { deny: 10, unlockTime: 120, failInterval: 900 })
  assert.deepEqual(ban.rules(""), { deny: 3, unlockTime: 600, failInterval: 900 })
})

test("banned for unlock_time after the deny-th failure, counted from the last one", () => {
  assert.equal(ban.left(tally(ten), conf, at("11:40:52")), 118)
  assert.equal(ban.left(tally(ten), conf, at("11:42:50")), 0)
})

test("fewer failures than deny, or invalid ones, ban no one", () => {
  assert.equal(ban.left(tally(ten.slice(1)), conf, at("11:40:52")), 0)
  assert.equal(ban.left(tally(ten).replace(/V\n$/, "I\n"), conf, at("11:40:52")), 0)
})

test("failures further apart than fail_interval do not add up", () => {
  const spread = ["10:00:00", ...ten.slice(1)]
  assert.equal(ban.left(tally(spread), conf, at("11:40:52")), 0)
})

test("the wait reads as minutes and padded seconds", () => {
  assert.equal(ban.countdown(118), "1:58")
  assert.equal(ban.countdown(60), "1:00")
  assert.equal(ban.countdown(5), "0:05")
})
