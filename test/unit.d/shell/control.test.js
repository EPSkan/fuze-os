const test = require("node:test")
const assert = require("node:assert/strict")
const control = require("../../../shell/Island/control.js")

test("wifi rows: the networks fuze lists, up to the limit", () => {
  const listing = { wifi: { on: true, present: true, networks: [
    { ssid: "Home" }, { ssid: "Cafe" }, { ssid: "Office" }, { ssid: "Neighbour" },
  ] } }
  assert.deepEqual(control.wifiRows(listing, 3).map(row => row.ssid), ["Home", "Cafe", "Office"])
  assert.deepEqual(control.wifiRows({ present: false }, 3), [])
  assert.deepEqual(control.wifiRows(null, 3), [])
})

test("bluetooth rows: own devices only", () => {
  const listing = { powered: true, devices: [
    { address: "AA:BB:CC:DD:EE:01", name: "Buds", icon: "headphones", paired: true, connected: true },
    { address: "AA:BB:CC:DD:EE:02", name: "", icon: "bluetooth", paired: true, connected: false },
    { address: "AA:BB:CC:DD:EE:03", name: "Stranger", paired: false, connected: false },
  ] }
  assert.deepEqual(control.bluetoothRows(listing, 5), [
    { address: "AA:BB:CC:DD:EE:01", name: "Buds", icon: "headphones", connected: true },
    { address: "AA:BB:CC:DD:EE:02", name: "AA:BB:CC:DD:EE:02", icon: "bluetooth", connected: false },
  ])
  assert.deepEqual(control.bluetoothRows({ present: false }, 5), [])
})

test("outputs: default first, inputs left out", () => {
  const list = [
    { name: "hdmi", kind: "output", default: false },
    { name: "mic", kind: "input", default: true },
    { name: "speakers", kind: "output", default: true },
  ]
  assert.deepEqual(control.outputs(list).map(device => device.name), ["speakers", "hdmi"])
})

test("parse: a failed command gives the fallback", () => {
  assert.deepEqual(control.parse('{"a":1}', null), { a: 1 })
  assert.equal(control.parse("", null), null)
})

test("power tab: sleep only on a computer, the actions that close apps ask again", () => {
  assert.deepEqual(control.sessionRows(false, "").map(row => row.id), ["suspend", "lock", "logout", "restart", "shutdown"])
  assert.deepEqual(control.sessionRows(true, "").map(row => row.id), ["lock", "logout", "restart", "shutdown"])
  assert.deepEqual(control.sessionRows(false, "").filter(row => row.confirm).map(row => row.id), ["logout", "restart", "shutdown"])
  assert.deepEqual(control.sessionRows(false, "restart").filter(row => row.asking).map(row => row.id), ["restart"])
})
