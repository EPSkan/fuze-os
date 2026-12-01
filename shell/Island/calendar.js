// The month grid of the status card's calendar, kept free of QML so Node can test it
// (test/unit.d/shell).

// Six weeks of `month` (0 to 11) of `year`, starting on `firstDay` (0 Sunday … 6 Saturday, as
// the locale says): [{ day, inMonth, today }], 42 of them. `today` is a Date.
function monthGrid(year, month, firstDay, today) {
  const first = new Date(year, month, 1)
  const offset = (first.getDay() - firstDay + 7) % 7
  const cells = []
  for (let index = 0; index < 42; index++) {
    const date = new Date(year, month, 1 - offset + index)
    cells.push({
      day: date.getDate(),
      year: date.getFullYear(),
      month: date.getMonth(),
      inMonth: date.getMonth() === month,
      today: date.getFullYear() === today.getFullYear() && date.getMonth() === today.getMonth() && date.getDate() === today.getDate(),
    })
  }
  return cells
}

if (typeof module !== "undefined") module.exports = { monthGrid, dateKey, eventsOnDay, providerUrl, upcoming }

function dateKey(date) {
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}-${String(date.getDate()).padStart(2, "0")}`
}

function eventsOnDay(events, date) {
  const key = dateKey(date)
  const start = new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime()
  const end = new Date(date.getFullYear(), date.getMonth(), date.getDate() + 1).getTime()
  return events.filter(event => event.all_day
    ? event.start <= key && key < event.end
    : Date.parse(event.start) < end && Date.parse(event.end) > start)
    .sort((a, b) => Number(b.all_day) - Number(a.all_day) || Date.parse(a.start) - Date.parse(b.start))
}

function providerUrl(value) {
  if (typeof value !== "string") return ""
  return /^https:\/\/(?:calendar\.google\.com|www\.google\.com|www\.icloud\.com)\//.test(value) ? value : ""
}

function upcoming(events, now) {
  const tomorrow = new Date(now.getFullYear(), now.getMonth(), now.getDate() + 1)
  return events.filter(event => event.all_day ? event.start >= dateKey(tomorrow) : Date.parse(event.start) >= tomorrow.getTime())
    .sort((a, b) => Date.parse(a.start + (a.all_day ? "T00:00:00" : "")) - Date.parse(b.start + (b.all_day ? "T00:00:00" : "")))
}
