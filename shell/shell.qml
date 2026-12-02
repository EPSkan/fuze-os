import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Services.UPower
import qs.AdminSeries
import qs.Commons
import qs.Dock
import qs.Island
import qs.Lock
import qs.Wallpaper
import qs.Welcome
import "Island/status.js" as Status

// The Fuze OS desktop shell: one bar per screen (ADR 0009). Started by fuze-shell.service.
ShellRoot {
  id: shell

  Component.onCompleted: Windows

  // What the island shows on the focused screen, and whether its control panel is open, for
  // scripts and acceptance tests.
  property string focusedMode: "idle"

  // Once per session, not per screen: a key or a low battery is heard once.
  readonly property bool batteryLow: Status.batteryLow(UPowerDeviceState.toString(UPower.displayDevice.state), UPower.displayDevice.percentage)
  onBatteryLowChanged: if (batteryLow) Quickshell.execDetached(["fuze", "sound", "play", "battery"])

  Process {
    running: true
    command: ["udevadm", "monitor", "--udev", "--subsystem-match=block/disk"]
    stdout: SplitParser {
      onRead: line => {
        if (Status.usbDiskAdded(line))
          Quickshell.execDetached(["fuze", "sound", "play", "usb"])
      }
    }
  }

  // A shortcut acts on the island of the screen the user is working on.
  function send(event, what) {
    bars.instances.filter(bar => bar.focused).forEach(bar => bar.send(event, what))
  }

  // Bars only exist once settings are loaded: every size and color they use comes from them.
  Variants {
    id: bars
    model: (Settings.ready && I18n.ready) ? Quickshell.screens : []

    Bar {
      contentItem.LayoutMirroring.enabled: I18n.rtl
      contentItem.LayoutMirroring.childrenInherit: true
      required property var modelData

      screen: modelData
      onModeChanged: if (focused) shell.focusedMode = mode
      onFocusedChanged: if (focused) shell.focusedMode = mode
    }
  }

  // The dock, an option for those who open apps with the pointer (dock.toml).
  Variants {
    model: (Settings.ready && I18n.ready) && Settings.all.dock?.enabled ? Quickshell.screens : []

    Dock {
      contentItem.LayoutMirroring.enabled: I18n.rtl
      contentItem.LayoutMirroring.childrenInherit: true
      required property var modelData

      screen: modelData
    }
  }

  Variants {
    model: (Settings.ready && I18n.ready) ? Quickshell.screens : []

    Wallpaper {
      required property var modelData

      screen: modelData
      tokens: Settings.theme
    }
  }

  LazyLoader {
    active: (Settings.ready && I18n.ready)

    Lock {
      tokens: Settings.theme
    }
  }

  LazyLoader {
    active: (Settings.ready && I18n.ready)

    Welcome {
      tokens: Settings.theme
    }
  }

  LazyLoader {
    active: (Settings.ready && I18n.ready)

    Admin {
      tokens: Settings.theme
    }
  }

  LazyLoader {
    active: (Settings.ready && I18n.ready)

    Xray {
      tokens: Settings.theme
    }
  }

  // `fuze config set` calls this so the shell follows settings and theme changes.
  IpcHandler {
    target: "settings"

    function reload(): void {
      Settings.reload()
    }
  }

  IpcHandler {
    target: "island"

    function mode(): string {
      return shell.focusedMode
    }
  }

  IpcHandler {
    target: "clipboard"
    function toggle(): void { shell.send("toggle", "clipboard") }
    function close(): void { shell.send("close", "clipboard") }
  }

  // The notification history, for a shortcut.
  IpcHandler {
    target: "notifications"

    function toggle(): void {
      shell.send("toggle", "center")
    }

    function count(): int {
      return Notifications.history.length
    }
  }

  IpcHandler {
    target: "launcher"

    function toggle(): void {
      shell.send("toggle", "home")
    }

    function close(): void {
      shell.send("close")
    }
  }
}
