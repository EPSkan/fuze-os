pragma ComponentBehavior: Bound

import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Services.UPower
import qs.Commons
import "control.js" as Control
import "model.js" as Model
import "status.js" as Status

// The control panel the status capsule opens into, like the Control Centre of macOS: Wi-Fi,
// Bluetooth, sound and brightness, battery, and the session's power actions in their own tab. Everything goes through the `fuze` command, the
// same the Settings app uses; each section's arrow opens its page there. Escape closes.
Column {
  id: root

  required property var tokens
  // One section only ("network", "bluetooth", "sound", "battery", "power"), as a tab of the
  // status card shows; empty for them all but power.
  property string section: ""
  property bool virtual: false
  // The action whose row asks to be clicked again.
  property string asking: ""
  signal done()

  function shows(name) {
    return section === "" || section === name
  }

  // Rows shown per list; the Settings app has the full lists.
  readonly property int rows: 4
  property var network: null
  property var bluetooth: null
  property var sound: []
  readonly property var outputs: Control.outputs(sound)
  property var energy: null
  property bool backlight: false
  property real brightness: 0
  // The secured network whose password is being typed.
  property string typing: ""
  readonly property var battery: UPower.displayDevice

  width: tokens.island.panel_width
  spacing: tokens.island.gap / 2
  topPadding: tokens.island.gap / 2
  bottomPadding: tokens.island.gap / 2
  focus: true
  Keys.onEscapePressed: root.done()

  function refresh() {
    networkList.running = true
    bluetoothList.running = true
    soundList.running = true
    if (root.shows("battery")) energyList.running = true
  }

  function run(command) {
    action.command = command
    action.running = true
  }

  function openSettings(page) {
    Quickshell.execDetached(["uwsm", "app", "--", "fuze-settings", page])
    root.done()
  }

  Component.onCompleted: {
    refresh()
    backlightCheck.running = true
  }

  Process {
    id: networkList
    command: ["fuze", "network", "list"]
    stdout: StdioCollector { onStreamFinished: root.network = Control.parse(text, null) }
  }

  // Open, the menu keeps scanning and follows what changes; it stops with the menu.
  Process {
    running: root.visible && root.shows("network")
    stdinEnabled: true
    command: ["fuze", "network", "watch"]
    stdout: SplitParser { onRead: data => root.network = Control.parse(data, root.network) }
  }

  Process {
    id: bluetoothList
    command: ["fuze", "bluetooth", "list"]
    stdout: StdioCollector { onStreamFinished: root.bluetooth = Control.parse(text, null) }
  }

  Process {
    id: soundList
    command: ["fuze", "sound", "list"]
    stdout: StdioCollector { onStreamFinished: root.sound = Control.parse(text, []) }
  }

  Process {
    id: energyList
    command: ["fuze", "system", "info"]
    stdout: StdioCollector { onStreamFinished: root.energy = Control.parse(text, null) }
  }

  Process {
    id: backlightCheck
    command: ["fuze-hw-backlight"]
    onExited: code => {
      root.backlight = code === 0
      if (root.backlight)
        brightnessRead.running = true
    }
  }

  Process {
    id: brightnessRead
    command: ["brightnessctl", "-m", "-e4"]
    stdout: StdioCollector { onStreamFinished: root.brightness = Math.max(0, Model.parseBrightness(text)) }
  }

  Process {
    id: action
    onExited: root.refresh()
  }

  // A new secured network: the password goes to the command's stdin, never on its command line.
  Process {
    id: join

    property string password: ""

    stdinEnabled: true
    onStarted: {
      write(password + "\n")
      password = ""
      stdinEnabled = false
    }
    onExited: {
      stdinEnabled = true
      root.refresh()
    }
  }

  RowFill {
    id: rowFill
    parent: root.parent
  }

  // Wi-Fi, or the wired link on a computer without Wi-Fi.
  Header {
    visible: root.shows("network")
    title: root.network?.wifi?.present ? I18n.tr("Wi-Fi") : I18n.tr("Wired")
    switchVisible: root.network?.wifi?.present ?? false
    on: root.network?.wifi?.on ?? false
    onToggled: root.run(["fuze", "network", "wifi", on ? "false" : "true"])
  }

  Repeater {
    // Keyed by SSID: a refresh updates the rows in place, so a password being typed survives it.
    model: ScriptModel {
      objectProp: "ssid"
      values: root.shows("network") && root.network?.wifi?.on ? Control.wifiRows(root.network, root.rows) : []
    }

    Column {
      id: network

      required property var modelData

      width: root.width

      Line {
        icon: network.modelData.icon
        label: network.modelData.ssid
        checked: network.modelData.active
        badge: network.modelData.secure ? "lock" : ""
        onClicked: {
          if (network.modelData.action === "password")
            root.typing = root.typing === network.modelData.ssid ? "" : network.modelData.ssid
          else
            root.run(["fuze", "network", network.modelData.action, network.modelData.ssid])
        }
      }

      Field {
        width: parent.width
        visible: root.typing === network.modelData.ssid
        input.focus: visible
        input.echoMode: TextInput.Password
        hint.text: I18n.tr("Password")
        onAccepted: {
          join.password = input.text
          join.command = ["fuze", "network", "connect", network.modelData.ssid]
          join.running = true
          input.text = ""
          root.typing = ""
        }
        Keys.onEscapePressed: root.typing = ""
      }
    }
  }

  Repeater {
    model: root.shows("network") ? (root.network?.wired ?? []) : []

    Line {
      required property var modelData

      icon: "ethernet"
      label: modelData.connection || modelData.device
      checked: modelData.connected
    }
  }

  Separator {
    visible: root.section === ""
  }

  Header {
    visible: root.shows("bluetooth") && root.bluetooth?.present !== false && root.bluetooth !== null
    title: I18n.tr("Bluetooth")
    on: root.bluetooth?.powered ?? false
    onToggled: root.run(["fuze", "bluetooth", "power", on ? "false" : "true"])
  }

  Repeater {
    model: root.shows("bluetooth") && root.bluetooth?.powered ? Control.bluetoothRows(root.bluetooth, root.rows) : []

    Line {
      required property var modelData

      icon: modelData.icon
      label: modelData.name
      checked: modelData.connected
      onClicked: root.run(["fuze", "bluetooth", modelData.connected ? "disconnect" : "connect", modelData.address])
    }
  }

  Separator {
    visible: root.section === "" && root.bluetooth?.present !== false && root.bluetooth !== null
  }

  Header {
    visible: root.shows("sound")
    title: I18n.tr("Sound")
    switchVisible: false
  }

  Slider {
    visible: root.shows("sound")
    width: parent.width
    tokens: root.tokens
    value: Osd.sink?.audio?.muted ? 0 : Math.min(1, Osd.sink?.audio?.volume ?? 0)
    onMoved: value => Osd.setVolume(value)
  }

  Repeater {
    model: root.shows("sound") ? (root.outputs.length > 1 ? root.outputs : []).concat(root.sound.filter(device => device.kind === "input")) : []

    Line {
      required property var modelData

      icon: modelData.kind === "input" ? "microphone" : "speaker"
      label: modelData.description || modelData.name
      checked: modelData.default
      onClicked: root.run(["fuze", "sound", "use", modelData.name])
    }
  }

  Header {
    visible: root.shows("battery") && root.backlight
    title: I18n.tr("Brightness")
    switchVisible: false
  }

  Slider {
    visible: root.shows("battery") && root.backlight
    width: parent.width
    tokens: root.tokens
    value: root.brightness
    onMoved: value => {
      root.brightness = value
      Osd.setBrightness(value)
    }
  }

  Separator {
    visible: root.section === "" && root.battery.isLaptopBattery
  }

  Line {
    visible: root.shows("battery") && root.battery.isLaptopBattery
    icon: Status.batteryIcon(UPowerDeviceState.toString(root.battery.state), root.battery.percentage)
    label: I18n.tr("Battery  {level} %", { level: Math.round(root.battery.percentage * 100) })
    onClicked: root.openSettings("energy")
  }

  Repeater {
    model: root.shows("battery") ? (root.energy?.power_profiles ?? []) : []
    Line {
      required property string modelData
      icon: ({ "power-saver": "leaf", balanced: "sliders", performance: "gauge" })[modelData]
      label: ({ "power-saver": I18n.tr("Power saver"), balanced: I18n.tr("Balanced"), performance: I18n.tr("Performance") })[modelData]
      checked: root.energy?.power_profile === modelData
      onClicked: root.run(["fuze", "system", "power-profile", modelData])
    }
  }

  Repeater {
    model: root.section === "power" ? Control.sessionRows(root.virtual, root.asking) : []
    Line {
      required property var modelData
      icon: ({ suspend: "moon", lock: "lock", logout: "logout", restart: "reboot", shutdown: "shutdown" })[modelData.id]
      label: modelData.asking
        ? ({ logout: I18n.tr("Log out now?"), restart: I18n.tr("Restart now?"), shutdown: I18n.tr("Shut down now?") })[modelData.id]
        : ({ suspend: I18n.tr("Sleep"), lock: I18n.tr("Lock"), logout: I18n.tr("Log out"), restart: I18n.tr("Restart"), shutdown: I18n.tr("Shut down") })[modelData.id]
      checked: modelData.asking
      onClicked: {
        if (modelData.confirm && !modelData.asking) {
          root.asking = modelData.id
          return
        }
        Quickshell.execDetached(["fuze", "session", modelData.id])
        root.done()
      }
    }
  }

  Separator { visible: root.section !== "" && root.section !== "power" }
  Line {
    visible: root.section !== "" && root.section !== "power"
    icon: ""
    label: ({ network: I18n.tr("Network Settings…"), bluetooth: I18n.tr("Bluetooth Settings…"), sound: I18n.tr("Sound Settings…"), battery: I18n.tr("Energy Settings…") })[root.section] ?? ""
    onClicked: root.openSettings(root.section === "battery" ? "energy" : root.section)
  }

  // Section controls stay here; the full Settings page is linked at the end of the menu.
  component Header: Item {
    id: header

    property string title
    property bool on: false
    property bool switchVisible: true
    signal toggled()

    width: root.width
    height: root.tokens.island.row_height

    Label {
      anchors.verticalCenter: parent.verticalCenter
      x: root.tokens.island.gap / 2
      text: header.title
      font.weight: Font.DemiBold
    }

    Toggle {
      anchors.right: parent.right
      anchors.verticalCenter: parent.verticalCenter
      tokens: root.tokens
      visible: header.switchVisible
      checked: header.on
      onToggled: header.toggled()
    }
  }

  // One network, device or output, as a Mac menu lists them: its glyph on a disc, lit when it is
  // the one in use, with a lock in the glyph's corner when it asks a password (as in Settings).
  component Line: HoverRow {
    id: line

    property string icon
    property string label
    property bool checked: false
    property string badge: ""

    fill: rowFill
    width: root.width
    height: root.tokens.island.row_height

    Rectangle {
      id: lineGlyph
      anchors.verticalCenter: parent.verticalCenter
      x: root.tokens.island.gap / 2
      width: line.icon !== "" ? root.tokens.icon.size + root.tokens.island.gap : 0
      height: width
      radius: width / 2
      color: line.checked ? root.tokens.color.island_text : root.tokens.color.island_highlight

      Icon {
        anchors.centerIn: parent
        name: line.icon
        color: line.checked ? root.tokens.color.island : root.tokens.color.island_text_dim
        size: root.tokens.icon.size
      }

      Icon {
        // On the disc's rim, along its diagonal: inside the disc, clear of the glyph's arcs.
        readonly property real corner: parent.width / 2 + (parent.width - size) / 2 * Math.SQRT1_2 - size / 2
        x: corner
        y: corner
        visible: line.badge !== ""
        name: line.badge
        color: line.checked ? root.tokens.color.island : root.tokens.color.island_text_dim
        size: root.tokens.icon.size * root.tokens.icon.badge
      }
    }

    Column {
      anchors.verticalCenter: parent.verticalCenter
      anchors.left: lineGlyph.right
      anchors.leftMargin: line.icon !== "" ? root.tokens.island.gap : 0
      anchors.right: parent.right
      anchors.rightMargin: root.tokens.island.gap / 2
      Label {
        width: parent.width
        text: line.label
        elide: Text.ElideRight
        color: line.checked ? root.tokens.color.island_text : root.tokens.color.island_text_dim
      }
    }
  }

  component Separator: Rectangle {
    width: root.width
    height: 1
    color: root.tokens.color.island_highlight
  }
}
