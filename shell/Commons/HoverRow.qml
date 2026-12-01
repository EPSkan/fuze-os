import QtQuick

// A row of a list: its list's fill comes to it under the pointer, a click runs it. The pointer on
// something inside the row (a button) still counts as on the row.
Item {
  id: root

  required property RowFill fill
  // The fill's lower corners on this row: a list's last row follows its card's corner.
  property real bottomRadius: Settings.theme.radius.small
  readonly property alias pressed: area.pressed
  signal clicked()

  scale: pressed && Settings.motion > 0 ? Settings.theme.animation.press_scale : 1

  Press on scale {}

  HoverHandler {
    cursorShape: Qt.PointingHandCursor
    // Off a row the fill fades, unless the pointer went straight to the next one.
    onHoveredChanged: {
      const fill = root.fill, row = root
      if (hovered)
        fill.moveTo(row)
      else
        Qt.callLater(() => {
          if (fill.row === row)
            fill.moveTo(null)
        })
    }
  }

  MouseArea {
    id: area
    anchors.fill: parent
    onClicked: root.clicked()
  }
}
