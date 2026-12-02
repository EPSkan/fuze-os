import QtQuick
import Quickshell
import Quickshell.Hyprland
import Quickshell.Io
import Quickshell.Wayland
import qs.Commons

// "xray" in the launcher (ADR 0073): the desktop goes dark on every screen, each window a white
// outline, as the Admin Series hunts for cheaters' X-ray. After the scan Fuze rises with his
// parcel, the label, and the account's sanction record: clean. It fades by itself, or at a click.
Scope {
  id: root

  required property var tokens
  readonly property var look: tokens.admin_series
  property bool hunting: false
  property bool verdict: false
  property bool leaving: false

  function hunt() {
    Hyprland.refreshToplevels()
    verdict = false
    leaving = false
    hunting = true
    scan.restart()
  }

  function leave() {
    leaving = true
    gone.restart()
  }

  Timer {
    id: scan
    interval: root.look.scan * Settings.pace
    onTriggered: {
      root.verdict = true
      stay.restart()
    }
  }

  Timer {
    id: stay
    interval: root.look.verdict * Settings.pace
    onTriggered: root.leave()
  }

  Timer {
    id: gone
    interval: root.tokens.animation.lock * Settings.pace
    onTriggered: root.hunting = false
  }

  IpcHandler {
    target: "xray"

    function hunt(): void {
      root.hunt()
    }
  }

  Variants {
    model: root.hunting ? Quickshell.screens : []

    PanelWindow {
      id: window

      required property var modelData
      readonly property var monitor: Hyprland.monitorFor(modelData)

      screen: modelData
      WlrLayershell.layer: WlrLayer.Overlay
      WlrLayershell.namespace: "fuze-xray"
      WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
      exclusionMode: ExclusionMode.Ignore
      anchors { top: true; bottom: true; left: true; right: true }
      color: "transparent"

      Item {
        anchors.fill: parent
        opacity: 0
        Component.onCompleted: opacity = Qt.binding(() => root.leaving ? 0 : 1)

        Behavior on opacity { NumberAnimation { duration: root.tokens.animation.lock * Settings.pace } }

        Rectangle {
          anchors.fill: parent
          color: root.tokens.color.blackout
          opacity: root.look.xray_dim
        }

        Repeater {
          model: Hyprland.toplevels.values.filter(toplevel => toplevel.workspace?.id === window.monitor?.activeWorkspace?.id && toplevel.lastIpcObject?.at)

          Rectangle {
            required property var modelData
            readonly property var place: modelData.lastIpcObject

            x: place.at[0] - window.monitor.x
            y: place.at[1] - window.monitor.y
            width: place.size[0]
            height: place.size[1]
            radius: root.tokens.window.radius
            color: root.tokens.color.xray_glass
            border.width: root.tokens.window.border
            border.color: root.tokens.color.xray_line
          }
        }

        Image {
          id: fuze

          readonly property real rest: parent.height - height

          anchors.right: parent.right
          height: parent.height * root.look.xray_share
          fillMode: Image.PreserveAspectFit
          source: `file://${Quickshell.env("FUZE_PATH")}/wallpapers/4-le-colis/fuze.png`
          y: root.verdict ? rest : parent.height

          Behavior on y {
            NumberAnimation {
              duration: root.look.enter * Settings.pace
              easing.type: Easing.BezierSpline
              easing.bezierCurve: root.tokens.animation.curve.enter.concat([1, 1])
            }
          }

          ThumbnailLabel {
            anchors.right: parent.horizontalCenter
            anchors.bottom: parent.top
            tokens: root.tokens
            text: I18n.tr("X-ray hunt")
          }
        }

        Rectangle {
          x: root.look.card_padding * 3
          anchors.bottom: parent.bottom
          anchors.bottomMargin: parent.height * (1 - root.look.xray_share) / 2
          width: record.implicitWidth + 2 * root.look.card_padding
          height: record.implicitHeight + 2 * root.look.card_padding
          radius: root.look.card_radius
          color: root.tokens.color.island
          opacity: root.verdict ? 1 : 0

          Behavior on opacity { NumberAnimation { duration: root.tokens.animation.quick * Settings.pace } }

          Column {
            id: record

            anchors.centerIn: parent
            spacing: root.tokens.island.gap

            Label {
              text: I18n.tr("{name}'s record", { name: Accounts.me?.name ?? "" })
              font.family: root.tokens.font.display
              font.pixelSize: root.tokens.font.px.title1
              font.weight: Font.Black
              font.capitalization: Font.AllUppercase
            }

            Label {
              text: I18n.tr("No sanction. No cheater on this PC.")
              color: root.tokens.color.island_text_dim
              font.pixelSize: root.tokens.font.px.title3
              font.weight: Font.DemiBold
            }
          }
        }

        MouseArea {
          anchors.fill: parent
          onClicked: root.leave()
        }
      }
    }
  }
}
