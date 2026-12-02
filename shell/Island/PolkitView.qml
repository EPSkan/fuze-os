import QtQuick
import qs.Commons

// An app asks for administrator rights: the island stays one line, a password field as the
// search field is one. The reason reads as the field's placeholder; a wrong password puts
// polkit's message there instead and the field waits again. Return answers, Escape refuses.
Item {
  id: root

  readonly property var tokens: Settings.theme
  readonly property var flow: Polkit.flow
  readonly property real line: tokens.island.height - tokens.island.padding
  // Kept once the request is over, as the view fades out: the words stay as they were. Set by
  // hand: a Binding with `when` writes the empty request before it stops.
  property string message: ""
  function hold() {
    if (flow)
      message = flow.supplementaryMessage || flow.message || I18n.tr("Password")
  }
  onFlowChanged: hold()
  Component.onCompleted: hold()

  Connections {
    target: root.flow ?? null

    function onMessageChanged() {
      root.hold()
    }

    function onSupplementaryMessageChanged() {
      root.hold()
    }
  }

  implicitWidth: tokens.island.line_width
  implicitHeight: line

  Icon {
    id: glyph
    anchors.verticalCenter: parent.verticalCenter
    name: "key"
    color: root.tokens.color.island_text
    size: root.tokens.icon.size
  }

  Item {
    anchors.left: glyph.right
    anchors.leftMargin: root.tokens.island.gap / 1.5
    anchors.right: parent.right
    height: parent.height
    clip: true

    SwapText {
      anchors.verticalCenter: parent.verticalCenter
      width: parent.width
      visible: !password.text
      text: root.message
      color: root.flow?.supplementaryMessage ? root.tokens.color.island_text : root.tokens.color.island_text_dim
      family: root.tokens.font.ui
      pixelSize: root.tokens.font.px.body
      duration: root.tokens.animation.fade * Settings.pace
    }

    Field {
      id: password

      anchors.fill: parent
      color: "transparent"
      input.anchors.leftMargin: 0
      input.anchors.rightMargin: 0
      input.focus: true
      input.echoMode: root.flow?.responseVisible ? TextInput.Normal : TextInput.Password
      onAccepted: {
        root.flow?.submit(text)
        text = ""
      }
      Keys.onEscapePressed: root.flow?.cancelAuthenticationRequest()
    }
  }
}
