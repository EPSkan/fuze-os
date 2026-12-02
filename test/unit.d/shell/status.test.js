const test = require("node:test")
const assert = require("node:assert/strict")
const status = require("../../../shell/Island/status.js")

test("network: wired beats wifi, nothing connected shows off", () => {
  assert.equal(status.networkIcon([{ type: "Wifi", connected: true }, { type: "Wired", connected: true }]), "ethernet")
  assert.equal(status.networkIcon([{ type: "Wifi", connected: true }, { type: "Wired", connected: false }]), "wifi")
  assert.equal(status.networkIcon([{ type: "Wifi", connected: false }]), "wifi-off")
  assert.equal(status.networkIcon(undefined), "wifi-off")
})

test("volume: muted or silent, then two levels", () => {
  assert.equal(status.volumeIcon(true, 0.8), "speaker-off")
  assert.equal(status.volumeIcon(false, 0), "speaker-off")
  assert.equal(status.volumeIcon(false, undefined), "speaker-off")
  assert.equal(status.volumeIcon(false, 0.3), "speaker-low")
  assert.equal(status.volumeIcon(false, 0.5), "speaker-high")
  assert.equal(status.volumeIcon(false, 1.2), "speaker-high")
})

test("bluetooth: off, on, or on with a device connected", () => {
  assert.equal(status.bluetoothIcon(false, [{ connected: true }]), "bluetooth-off")
  assert.equal(status.bluetoothIcon(true, [{ connected: false }]), "bluetooth")
  assert.equal(status.bluetoothIcon(true, undefined), "bluetooth")
  assert.equal(status.bluetoothIcon(true, [{ connected: false }, { connected: true }]), "bluetooth-connected")
})

test("brightness: the sun dims below half", () => {
  assert.equal(status.brightnessIcon(0.2), "brightness-down")
  assert.equal(status.brightnessIcon(0.5), "brightness-up")
})

test("battery: charging glyph, then four levels", () => {
  assert.equal(status.batteryIcon("Charging", 0.2), "battery-charging")
  assert.equal(status.batteryIcon("Discharging", 0.95), "battery-full")
  assert.equal(status.batteryIcon("Discharging", 0.7), "battery-high")
  assert.equal(status.batteryIcon("Discharging", 0.4), "battery-medium")
  assert.equal(status.batteryIcon("Discharging", 0.1), "battery-low")
})

test("battery: the bar shows the level alone, rounded, with no percent sign", () => {
  assert.equal(status.batteryLevel(0.824), "82")
  assert.equal(status.batteryLevel(1), "100")
  assert.equal(status.batteryLevel(0.005), "1")
})

test("every icon status.js can return exists in glyphs.js", () => {
  const { glyphs } = require("../../../shell/Commons/glyphs.js")
  const names = [
    status.networkIcon([{ type: "Wired", connected: true }]), status.networkIcon([{ type: "Wifi", connected: true }]), status.networkIcon([]),
    status.volumeIcon(true, 0), status.volumeIcon(false, 0.2), status.volumeIcon(false, 0.9),
    status.bluetoothIcon(false, []), status.bluetoothIcon(true, []), status.bluetoothIcon(true, [{ connected: true }]),
    status.brightnessIcon(0.2), status.brightnessIcon(0.9),
    ...["Charging", "Discharging"].flatMap(state => [0.1, 0.4, 0.7, 0.95].map(level => status.batteryIcon(state, level))),
  ]
  for (const name of names) assert.ok(glyphs[name], name)
})

test("battery: low only while discharging under a tenth", () => {
  assert.equal(status.batteryLow("Discharging", 0.09), true)
  assert.equal(status.batteryLow("Discharging", 0.1), false)
  assert.equal(status.batteryLow("Charging", 0.05), false)
  assert.equal(status.batteryLow("Unknown", 0), false)
})

test("volume: heard once as it reaches the 100 % the bar shows", () => {
  assert.equal(status.volumeMaxed(0.95, 1), true)
  assert.equal(status.volumeMaxed(0.95, 0.9999), true)
  assert.equal(status.volumeMaxed(1, 1), false)
  assert.equal(status.volumeMaxed(0.5, 0.6), false)
  assert.equal(status.volumeMaxed(1, 0.95), false)
})

test("usb: a disk added under a USB port, nothing else", () => {
  const line = (action, path) => `UDEV  [5123.402871] ${action}      ${path} (block)`
  const key = "/devices/pci0000:00/0000:00:14.0/usb2/2-1/2-1:1.0/host6/target6:0:0/6:0:0:0/block/sdb"
  assert.equal(status.usbDiskAdded(line("add", key)), true)
  assert.equal(status.usbDiskAdded(line("remove", key)), false)
  assert.equal(status.usbDiskAdded(line("add", "/devices/pci0000:00/0000:00:1d.0/nvme/nvme0/nvme0n1")), false)
  assert.equal(status.usbDiskAdded("monitor will print the received events for:"), false)
})

test("the panel's buttons: each status opens its section, a link that is up is lit, the shortcuts follow", () => {
  const items = [{ id: "network", icon: "wifi" }, { id: "bluetooth", icon: "bluetooth-off" }, { id: "sound", icon: "speaker-high" }]
  const buttons = status.buttons(items, [{ icon: "bell", open: "center" }])
  assert.deepEqual(buttons.map(button => button.tab || button.open), ["network", "bluetooth", "sound", "center"])
  assert.deepEqual(buttons.map(button => button.lit), [true, false, false, false])
  assert.equal(status.buttons([{ id: "network", icon: "wifi-off" }, { id: "bluetooth", icon: "bluetooth" }], [])[0].lit, false)
  assert.equal(status.buttons([{ id: "bluetooth", icon: "bluetooth" }], [])[0].lit, true)
})
