// Which status icon to show, and when a status calls for a sound, kept free of QML so Node can
// test it (test/unit.d/shell).

// Below this level, a discharging battery says so once (sounds/battery.ogg).
const LOW_BATTERY = 0.1

// devices: [{ type: "Wifi" | "Wired", connected: bool }]. Wired wins: it is the faster link.
function networkIcon(devices) {
  const up = (devices || []).filter(device => device.connected)
  if (up.some(device => device.type === "Wired")) return "ethernet"
  if (up.some(device => device.type === "Wifi")) return "wifi"
  return "wifi-off"
}

// volume is 0 to 1: the speaker loses its outer wave in the lower half.
function volumeIcon(muted, volume) {
  if (muted || !(volume > 0)) return "speaker-off"
  return volume >= 0.5 ? "speaker-high" : "speaker-low"
}

// devices: [{ connected: bool }], the adapter's.
function bluetoothIcon(enabled, devices) {
  if (!enabled) return "bluetooth-off"
  return (devices || []).some(device => device.connected) ? "bluetooth-connected" : "bluetooth"
}

// level is 0 to 1: the sun dims in the lower half.
function brightnessIcon(level) {
  return level >= 0.5 ? "brightness-up" : "brightness-down"
}

// percentage is 0 to 1, as UPower reports it.
function batteryIcon(state, percentage) {
  if (state === "Charging" || state === "PendingCharge") return "battery-charging"
  if (percentage >= 0.9) return "battery-full"
  if (percentage >= 0.6) return "battery-high"
  if (percentage >= 0.3) return "battery-medium"
  return "battery-low"
}

// The figure beside the battery in the bar: the level alone, no percent sign.
function batteryLevel(percentage) {
  return String(Math.round(percentage * 100))
}

// percentage is 0 to 1: true while on battery under LOW_BATTERY, so the sound plays as it crosses.
function batteryLow(state, percentage) {
  return state === "Discharging" && percentage < LOW_BATTERY
}

// Volumes are 0 to 1, read as the bar's rounded percent: true as the volume reaches 100 %, so the
// sound plays once on the way up (sounds/loud.ogg).
function volumeMaxed(before, after) {
  return Math.round(before * 100) < 100 && Math.round(after * 100) >= 100
}

// A line of `udevadm monitor --udev --subsystem-match=block/disk`: a whole disk added under a USB
// port, a key or an external drive.
function usbDiskAdded(line) {
  return /^UDEV\s.*\sadd\s+\S*\/usb\d.*\(block\)$/.test(line.trim())
}

// The round buttons of the island's panel: the status items, each opening its section and lit
// while its link is up (a network connected, Bluetooth on), then the shortcuts as they are.
function buttons(items, shortcuts) {
  const off = ["wifi-off", "bluetooth-off"]
  return items.map(item => Object.assign({}, item, {
    tab: item.id,
    lit: ["network", "bluetooth"].includes(item.id) && !off.includes(item.icon),
  })).concat(shortcuts.map(shortcut => Object.assign({ lit: false }, shortcut)))
}

if (typeof module !== "undefined") module.exports = { buttons, networkIcon, volumeIcon, bluetoothIcon, brightnessIcon, batteryIcon, batteryLevel, batteryLow, volumeMaxed, usbDiskAdded }
