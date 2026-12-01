import QtQuick

// A one-line text field on a rounded fill: a dim hint while empty, Return hands the text over.
// Drawn in a shape of its own (the island's search and password lines), it is given no fill.
Rectangle {
  id: root

  property alias input: input
  property alias text: input.text
  property alias hint: hint
  signal accepted()

  height: Settings.theme.island.row_height
  radius: Settings.theme.radius.medium
  color: Settings.theme.color.island_highlight

  TextInput {
    id: input

    anchors.fill: parent
    anchors.leftMargin: Settings.theme.island.padding
    anchors.rightMargin: Settings.theme.island.padding
    verticalAlignment: TextInput.AlignVCenter
    clip: true
    color: Settings.theme.color.island_text
    // Read on any fill: the island's, a field's own, the lock screen's glass.
    selectionColor: Settings.theme.color.island_text_dim
    selectedTextColor: Settings.theme.color.island
    font.family: Settings.theme.font.ui
    font.pixelSize: Settings.theme.font.px.body

    Label {
      id: hint
      anchors.verticalCenter: parent.verticalCenter
      width: parent.width
      visible: !input.text
      elide: Text.ElideRight
      color: Settings.theme.color.island_text_dim
    }

    // Keys given to the field come before the text's own: the text would take Up and Down to
    // move its caret first.
    Keys.forwardTo: [root]
    onAccepted: root.accepted()
  }
}
