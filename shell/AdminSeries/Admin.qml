import QtQuick
import Quickshell
import Quickshell.Hyprland
import Quickshell.Wayland
import qs.Commons

// An app asks for administrator rights (ADR 0073): while the island holds the password, Fuze steps
// in from the right of the same screen with his computer and the ADMIN label, and leaves with the
// request. Clicks go through him.
Scope {
  id: root

  required property var tokens
  readonly property var look: tokens.admin_series
  // Where the label sits on the picture, as shares of it: across his computer's screen.
  readonly property real labelX: 0.05
  readonly property real labelY: 0.3

  Timer {
    id: leaving
    interval: root.look.enter * Settings.pace
  }

  Connections {
    target: Polkit
    function onActiveChanged() {
      if (!Polkit.active)
        leaving.restart()
    }
  }

  Variants {
    model: Polkit.active || leaving.running ? Quickshell.screens.filter(screen => screen.name === (Hyprland.focusedMonitor?.name ?? screen.name)) : []

    PanelWindow {
      id: window

      required property var modelData

      screen: modelData
      WlrLayershell.layer: WlrLayer.Top
      WlrLayershell.namespace: "fuze-admin"
      WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
      exclusionMode: ExclusionMode.Ignore
      anchors { right: true; bottom: true }
      implicitHeight: Math.round(screen.height * root.look.admin_share)
      implicitWidth: Math.round(implicitHeight * fuze.sourceSize.width / Math.max(1, fuze.sourceSize.height))
      color: "transparent"
      mask: Region {}

      Image {
        id: fuze

        width: parent.width
        height: parent.height
        source: `file://${Quickshell.env("FUZE_PATH")}/wallpapers/3-le-pc/fuze.png`
        x: width
        Component.onCompleted: x = Qt.binding(() => Polkit.active ? 0 : width)

        Behavior on x {
          NumberAnimation {
            duration: root.look.enter * Settings.pace
            easing.type: Easing.BezierSpline
            easing.bezierCurve: root.tokens.animation.curve.enter.concat([1, 1])
          }
        }

        ThumbnailLabel {
          x: parent.width * root.labelX
          y: parent.height * root.labelY
          tokens: root.tokens
          text: I18n.tr("Admin")
        }
      }
    }
  }
}
