import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import qs.Commons

// An account's first session, on every screen (ADR 0072): the meme, its line, and a sentence that
// changes until the last one or a click. It then fades onto the desktop, plays the welcome sound
// and leaves its marker: a shell restarted before that welcomes again.
Scope {
  id: root

  required property var tokens

  readonly property string stateHome: Quickshell.env("XDG_STATE_HOME") || `${Quickshell.env("HOME")}/.local/state`
  readonly property string marker: `${stateHome}/fuze/welcomed`
  readonly property var lines: [
    I18n.tr("Getting OUR desktop ready."),
    I18n.tr("Your files are becoming OUR files."),
    I18n.tr("This can take a few minutes. OUR minutes."),
    I18n.tr("Welcome, comrade.")
  ]
  property bool welcoming: false
  property bool leaving: false
  property int line: 0

  function leave() {
    if (leaving)
      return
    leaving = true
    gone.restart()
    Quickshell.execDetached(["fuze", "sound", "play", "welcome"])
    Quickshell.execDetached(["install", "-D", "-m", "644", "/dev/null", marker])
  }

  FileView {
    path: root.marker
    onLoadFailed: root.welcoming = true
  }

  Timer {
    interval: root.tokens.welcome.line_duration * Settings.pace
    repeat: true
    running: root.welcoming && !root.leaving
    onTriggered: root.line < root.lines.length - 1 ? root.line += 1 : root.leave()
  }

  Timer {
    id: gone
    interval: root.tokens.animation.lock * Settings.pace
    onTriggered: root.welcoming = false
  }

  Variants {
    model: root.welcoming ? Quickshell.screens : []

    PanelWindow {
      id: window

      required property var modelData

      screen: modelData
      WlrLayershell.layer: WlrLayer.Overlay
      WlrLayershell.namespace: "fuze-welcome"
      WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
      exclusionMode: ExclusionMode.Ignore
      anchors { top: true; bottom: true; left: true; right: true }
      color: "transparent"

      Rectangle {
        anchors.fill: parent
        color: root.tokens.color.surface
        opacity: 0
        Component.onCompleted: opacity = Qt.binding(() => root.leaving ? 0 : 1)

        Behavior on opacity {
          NumberAnimation {
            duration: root.tokens.animation.lock * Settings.pace
            easing.type: Easing.BezierSpline
            easing.bezierCurve: root.tokens.animation.curve.in_out.concat([1, 1])
          }
        }

        Column {
          anchors.centerIn: parent
          spacing: root.tokens.welcome.gap

          Image {
            anchors.horizontalCenter: parent.horizontalCenter
            height: window.height * root.tokens.welcome.picture_share
            fillMode: Image.PreserveAspectFit
            source: `file://${Quickshell.env("FUZE_PATH")}/welcome/notre.jpg`
          }

          Label {
            anchors.horizontalCenter: parent.horizontalCenter
            text: I18n.tr("Welcome to OUR OS")
            color: root.tokens.color.text
            font.family: root.tokens.font.display
            font.pixelSize: root.tokens.font.px.large_title
            font.weight: Font.Bold
          }

          SwapText {
            anchors.horizontalCenter: parent.horizontalCenter
            text: root.lines[root.line]
            color: root.tokens.color.text_dim
            family: root.tokens.font.ui
            pixelSize: root.tokens.font.px.title3
            duration: root.tokens.animation.quick * Settings.pace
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
