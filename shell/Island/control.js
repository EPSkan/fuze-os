// Control panel logic, kept free of QML so Node can test it (test/unit.d/shell). It reads what
// `fuze network list`, `fuze bluetooth list` and `fuze sound list` print.

// The networks worth a row, the joined one first, with the glyph and the click action fuze
// gives each.
function wifiRows(listing, limit) {
  return ((listing && listing.wifi && listing.wifi.networks) || []).slice(0, limit)
}

// The user's own devices (paired or connected), connected first as listed; a click connects or
// disconnects. New devices are paired from the Settings app, where scanning lives.
function bluetoothRows(listing, limit) {
  return ((listing && listing.devices) || [])
    .filter(device => device.paired || device.connected)
    .slice(0, limit)
    .map(device => ({ address: device.address, name: device.name || device.address, icon: device.icon, connected: device.connected }))
}

// The sound outputs, default first; the list only matters with more than one.
function outputs(devices) {
  return (devices || [])
    .filter(device => device.kind === "output")
    .sort((a, b) => (b.default === true) - (a.default === true))
}

// JSON a command printed, or `fallback` when it printed nothing usable (the command failed).
function parse(text, fallback) {
  try {
    return JSON.parse(text)
  } catch (error) {
    return fallback
  }
}

// The power tab's actions, as `fuze session` names them. Sleep only on a computer: a VM's host
// sleeps for it. Log out, restart and shut down close every app: their first click asks again.
function sessionRows(virtual, asking) {
  return ["suspend", "lock", "logout", "restart", "shutdown"]
    .filter(id => id !== "suspend" || !virtual)
    .map(id => ({ id, confirm: id !== "suspend" && id !== "lock", asking: id === asking }))
}

if (typeof module !== "undefined") module.exports = { wifiRows, bluetoothRows, outputs, parse, sessionRows }
