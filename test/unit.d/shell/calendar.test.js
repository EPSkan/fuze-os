const test = require("node:test")
const assert = require("node:assert/strict")
const calendar = require("../../../shell/Island/calendar.js")

test("october 2026 on Monday-first weeks", () => {
  // 1 October 2026 is a Thursday: three days of September come first.
  const grid = calendar.monthGrid(2026, 9, 1, new Date(2026, 9, 4))
  assert.equal(grid.length, 42)
  assert.deepEqual(grid.slice(0, 4).map(cell => [cell.day, cell.inMonth]), [[28, false], [29, false], [30, false], [1, true]])
  assert.equal(grid.filter(cell => cell.inMonth).length, 31)
  assert.deepEqual(grid.filter(cell => cell.today).map(cell => cell.day), [4])
})

test("Sunday-first weeks move the start", () => {
  const grid = calendar.monthGrid(2026, 9, 0, new Date(2000, 0, 1))
  assert.deepEqual(grid.slice(0, 5).map(cell => cell.day), [27, 28, 29, 30, 1])
  assert.equal(grid.some(cell => cell.today), false)
})

test("civil all-day dates use an exclusive end and timed events can cross midnight", () => {
  const events = [
    { id: "day", all_day: true, start: "2026-10-25", end: "2026-10-26" },
    { id: "midnight", all_day: false, start: "2026-10-24T23:00:00Z", end: "2026-10-25T03:00:00Z" },
  ]
  assert.equal(calendar.eventsOnDay(events, new Date(2026, 9, 25)).some(e => e.id === "day"), true)
  assert.equal(calendar.eventsOnDay(events, new Date(2026, 9, 26)).some(e => e.id === "day"), false)
  assert.equal(calendar.eventsOnDay(events, new Date(2026, 9, 25)).some(e => e.id === "midnight"), true)
  assert.equal(calendar.dateKey(new Date(2026, 0, 2)), "2026-01-02")
})

test("only provider HTTPS event links can be opened", () => {
  assert.equal(calendar.providerUrl("https://www.icloud.com/calendar/"), "https://www.icloud.com/calendar/")
  for (const url of ["file:///tmp/x", "javascript:alert(1)", "https://www.icloud.com.attacker.test/", "https://www.icloud.com@attacker.test/"]) assert.equal(calendar.providerUrl(url), "")
})

test("upcoming events start after today and preserve provider occurrences", () => {
  const events = [
    { id: "today", all_day: true, start: "2026-10-25", end: "2026-10-26" },
    { id: "future", all_day: true, start: "2026-10-26", end: "2026-10-27" },
  ]
  assert.deepEqual(calendar.upcoming(events, new Date(2026, 9, 25)).map(e => e.id), ["future"])
})

test("upcoming times sort by their instant across different timezone offsets", () => {
  const events = [
    { id: "later", all_day: false, start: "2026-10-26T09:00:00+02:00", end: "2026-10-26T10:00:00+02:00" },
    { id: "earlier", all_day: false, start: "2026-10-26T10:00:00+09:00", end: "2026-10-26T11:00:00+09:00" },
  ]
  assert.deepEqual(calendar.upcoming(events, new Date(2026, 9, 25)).map(e => e.id), ["earlier", "later"])
})
