import QtQuick
import Quickshell.Bluetooth
import Quickshell.Networking
import Quickshell.Services.Pipewire
import Quickshell.Services.UPower
import qs.Commons
import "status.js" as Status

// What the island's panel offers as round buttons: network, Bluetooth, sound, the session's
// power actions and the battery, each a glyph and a name. Bluetooth and battery only when the
// hardware exists: a button that can do nothing would mislead.
Item {
  id: root

  readonly property var sink: Pipewire.defaultAudioSink
  readonly property var adapter: Bluetooth.defaultAdapter
  readonly property var battery: UPower.displayDevice
  readonly property string network: Status.networkIcon(Networking.devices.values.map(device => ({
    type: DeviceType.toString(device.type),
    connected: device.connected,
  })))
  readonly property real volume: sink?.audio?.volume ?? 0
  readonly property bool muted: sink?.audio?.muted ?? true
  readonly property string batteryIcon: Status.batteryIcon(UPowerDeviceState.toString(battery.state), battery.percentage)
  readonly property string batteryLevel: Status.batteryLevel(battery.percentage)

  readonly property var items: [{ id: "network", icon: network, label: network === "wifi" ? I18n.tr("Wi-Fi") : network === "ethernet" ? I18n.tr("Wired") : I18n.tr("Offline") }]
    .concat(adapter ? [{ id: "bluetooth", icon: Status.bluetoothIcon(adapter.enabled, adapter.devices.values), label: I18n.tr("Bluetooth") }] : [])
    .concat([{ id: "sound", icon: Status.volumeIcon(muted, volume), label: I18n.tr("Sound  {level} %", { level: muted ? 0 : Math.round(volume * 100) }) }])
    .concat([{ id: "power", icon: "shutdown", label: I18n.tr("Shut down") }])
    .concat(battery.isLaptopBattery ? [{ id: "battery", icon: batteryIcon, label: I18n.tr("Battery  {level} %", { level: batteryLevel }) }] : [])

  // Pipewire only fills in volume and mute for nodes something is tracking.
  PwObjectTracker {
    objects: [root.sink]
  }
}
