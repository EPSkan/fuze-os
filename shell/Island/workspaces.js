// A screen's workspace places, kept free of QML so Node can test it (test/unit.d/shell). The
// same rule as Super+N in hypr/fuze/workspaces.lua: the two must agree.

// Workspace N of a screen is id base + N (base = screen id x 10, N from 1 to 9), so a number
// never shifts: Hyprland drops an empty workspace once it is left, its place stays, empty, up
// to the screen's last. Workspaces handed over by an unplugged screen (ids outside the range)
// follow, by id.
const range = 9

// `mine`: this screen's workspace ids; `base`: its screen id x 10. The places' ids, in order.
function places(mine, base) {
  const own = mine.filter(id => id > base && id <= base + range)
  const last = own.length ? Math.max(...own) - base : 0
  const result = []
  for (let number = 1; number <= last; number++)
    result.push(base + number)
  return result.concat(mine.filter(id => !own.includes(id)).sort((a, b) => a - b))
}

// `current` with the places of `shown` it no longer has kept where they were, so they can shrink
// away.
function keep(shown, current) {
  const result = current.slice()
  let at = 0
  for (const id of shown) {
    const found = result.indexOf(id)
    if (found >= 0)
      at = found + 1
    else
      result.splice(at++, 0, id)
  }
  return result
}

if (typeof module !== "undefined") module.exports = { places, keep }
