import QtQuick
import Quickshell
import Quickshell.Wayland
import qs.Commons
import qs.Greeter

// The login screen, run by fuze-greeter: the lock screen's look on every screen, the password on
// the first. It shares the shell's theme, logo and components.
ShellRoot {
  Variants {
    model: Settings.ready && I18n.ready ? Quickshell.screens.slice(1) : []

    PanelWindow {
      required property var modelData

      screen: modelData
      anchors {
        top: true
        bottom: true
        left: true
        right: true
      }
      color: "transparent"
      exclusionMode: ExclusionMode.Ignore
      WlrLayershell.layer: WlrLayer.Overlay
      WlrLayershell.namespace: "fuze-greeter-screen"

      LoginScreen {
        tokens: Settings.theme
        output: ({ name: modelData.name, description: "" })
        prompt: false
        opacity: presence
      }
    }
  }

  LazyLoader {
    active: Settings.ready && I18n.ready && Quickshell.screens.length > 0

    LoginWindow {
      screen: Quickshell.screens[0]
      tokens: Settings.theme
    }
  }
}
