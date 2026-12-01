// The time as the datetime.clock setting asks: "14:05" on a 24-hour clock, "2:05" on a 12-hour
// one, its "PM" apart (`meridiem`) so a big clock can leave it out, as a Mac's lock screen does.
// Kept free of QML for Node tests.
function time(hours, minutes, clock) {
  const shown = clock === "12h" ? (hours % 12 || 12) : String(hours).padStart(2, "0")
  return `${shown}:${String(minutes).padStart(2, "0")}`
}

function meridiem(hours, clock) {
  return clock === "12h" ? (hours < 12 ? "AM" : "PM") : ""
}

if (typeof module !== "undefined") module.exports = { time, meridiem }
