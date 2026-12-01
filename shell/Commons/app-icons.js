// Paths and shortened ids can name another application. Only complete declared names qualify.
function drawingName(item, available) {
  return [item.icon, item.id].find(name => name && !name.includes("/") && available.has(name)) ?? ""
}

// A notification or a pad names its app loosely: the first name an installed entry answers to,
// else only the icon the sender carries. The bare name never stands in for an entry: Orca the IDE
// sends "orca", which is the GNOME screen reader's drawing.
function entryNamed(names, lookup, carried) {
  for (const name of names) {
    const entry = name && lookup(name)
    if (entry) return entry
  }
  return { icon: carried ?? "" }
}

if (typeof module !== "undefined") module.exports = { drawingName, entryNamed }
