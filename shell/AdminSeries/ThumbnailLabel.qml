import QtQuick
import qs.Commons

// The red label of Fuze's thumbnails (ADR 0073): one word in white Montserrat Black Italic
// capitals on the channel's red, its dark edge under it, tilted and slanted as on the videos.
Item {
  id: root

  required property var tokens
  property alias text: word.text
  readonly property var look: tokens.admin_series

  implicitWidth: word.implicitWidth + 2 * look.label_padding
  implicitHeight: word.implicitHeight + look.label_padding
  transform: [
    Matrix4x4 { matrix: Qt.matrix4x4(1, Math.tan(root.look.slant * Math.PI / 180), 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1) },
    Rotation { angle: root.look.tilt; origin.x: root.width / 2; origin.y: root.height / 2 }
  ]

  Rectangle {
    anchors.fill: parent
    anchors.topMargin: root.look.edge
    anchors.bottomMargin: -root.look.edge
    color: root.tokens.brand.red_edge
  }

  Rectangle {
    anchors.fill: parent
    color: root.tokens.brand.red
  }

  Text {
    id: word
    anchors.centerIn: parent
    color: root.tokens.color.label_ink
    font.family: root.tokens.font.display
    font.pixelSize: root.tokens.font.px.label
    font.weight: Font.Black
    font.italic: true
    font.capitalization: Font.AllUppercase
  }
}
