// The island's lower corners: half its height on one line, the charter's large corner once it is
// a card.
// The corner eases from one to the other over the first half line of growth, so it never jumps.
function radius(height, line, large) {
  return Math.min(height / 2, line / 2 + (large - line / 2) * Math.max(0, Math.min(1, (height - line) / (line / 2))))
}

if (typeof module !== "undefined") module.exports = { radius }
