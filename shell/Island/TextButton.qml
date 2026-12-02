import QtQuick
import qs.Commons

// Words that do something on click, one line of the island tall: dim at rest, lit on a rounded
// fill under the pointer or while checked.
Rectangle {
  id: root

  readonly property var tokens: Settings.theme
  property alias text: label.text
  // An app's drawing before the words.
  property alias image: picture.source
  property alias acceptedButtons: area.acceptedButtons
  property bool checked: false
  readonly property bool lit: checked || area.containsMouse
  signal clicked(var mouse)

  implicitWidth: content.implicitWidth + tokens.island.padding
  implicitHeight: tokens.island.height - tokens.island.padding
  radius: tokens.radius.medium
  color: lit ? tokens.color.island_highlight : "transparent"
  scale: area.pressed && Settings.motion > 0 ? tokens.animation.press_scale : 1

  Behavior on color { ColorAnimation { duration: root.tokens.animation.hover_fade * Settings.pace } }
  Press on scale {}

  Row {
    id: content

    anchors.centerIn: parent
    spacing: root.tokens.island.gap / 2

    Image {
      id: picture
      anchors.verticalCenter: parent.verticalCenter
      visible: status === Image.Ready
      sourceSize.width: root.tokens.font.px.body
      sourceSize.height: root.tokens.font.px.body
    }

    Label {
      id: label
      anchors.verticalCenter: parent.verticalCenter
      color: root.lit ? root.tokens.color.island_text : root.tokens.color.island_text_dim

      Behavior on color { ColorAnimation { duration: root.tokens.animation.hover_fade * Settings.pace } }
    }
  }

  MouseArea {
    id: area
    anchors.fill: parent
    hoverEnabled: true
    cursorShape: Qt.PointingHandCursor
    onClicked: mouse => root.clicked(mouse)
  }
}
