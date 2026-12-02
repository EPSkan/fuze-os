import QtQuick
import Quickshell.Io
import qs.Commons
import "dock.js" as Dock

// The right-click menu of a dock icon: its windows, then New window, Keep in Dock, Open at Login
// and Quit. Opens beside the icon, on the side away from the screen edge.
Rectangle {
  id: root

  readonly property var tokens: Settings.theme
  readonly property var look: tokens.dock
  required property string edge
  required property Item dockBody
  required property real maxHeight
  // The dock item the menu is for, null when closed.
  property var item: null
  property Item anchorItem: null
  property var atLogin: []
  readonly property var labels: ({
    new: I18n.tr("New window"),
    pin: I18n.tr("Keep in Dock"),
    login: I18n.tr("Open at Login"),
    quit: I18n.tr("Quit"),
    quitAll: I18n.tr("Close All Windows"),
    open: I18n.tr("Open"),
    empty: I18n.tr("Empty Trash"),
  })
  readonly property var entries: item?.trash ? Dock.trashMenu(labels) : item ? Dock.menu(item, atLogin, labels) : []
  readonly property real rowHeight: tokens.island.row_height

  signal chosen(var entry, var item)

  function open(item, anchorItem) {
    root.anchorItem = anchorItem
    root.item = item
    autostart.running = true
  }

  visible: item !== null
  // A menu opened again starts with no fill: it fades in on the first row hovered.
  onItemChanged: {
    rowFill.moveTo(null)
    scroll.contentY = 0
  }
  width: look.menu_width
  height: Math.min(maxHeight, column.implicitHeight + 2 * look.padding)
  radius: tokens.radius.large
  color: tokens.color.island
  focus: visible
  Keys.onEscapePressed: root.item = null

  readonly property point anchorAt: anchorItem ? anchorItem.mapToItem(parent, 0, 0) : Qt.point(0, 0)
  x: edge === "bottom"
    ? Math.max(tokens.window.gap_outer, Math.min(parent.width - width - tokens.window.gap_outer, anchorAt.x + (anchorItem?.width ?? 0) / 2 - width / 2))
    : edge === "left" ? dockBody.x + dockBody.width + look.gap : dockBody.x - width - look.gap
  y: edge === "bottom"
    ? dockBody.y - height - look.gap
    : Math.max(tokens.window.gap_outer, Math.min(parent.height - height - tokens.window.gap_outer, anchorAt.y + (anchorItem?.height ?? 0) / 2 - height / 2))

  // Whether the app opens at login is asked each time the menu opens: Settings may have changed it.
  Process {
    id: autostart
    command: ["fuze", "autostart", "list"]
    stdout: StdioCollector {
      onStreamFinished: root.atLogin = JSON.parse(text).map(app => app.id)
    }
  }

  Flickable {
    id: scroll

    x: root.look.padding / 2
    y: root.look.padding
    width: root.width - root.look.padding
    height: root.height - 2 * root.look.padding
    contentHeight: column.implicitHeight
    clip: true
    boundsBehavior: Flickable.StopAtBounds
    onContentYChanged: rowFill.moveTo(null)
  }

  RowFill {
    id: rowFill
    parent: scroll.contentItem
  }

  Column {
    id: column

    parent: scroll.contentItem
    width: scroll.width

    Repeater {
      model: root.entries

      Item {
        id: row

        required property var modelData

        width: column.width
        height: modelData.id === "separator" ? root.look.gap * 2 : root.rowHeight

        Rectangle {
          visible: row.modelData.id === "separator"
          anchors.centerIn: parent
          width: parent.width - root.look.padding
          height: 1
          color: root.tokens.color.island_highlight
        }

        HoverRow {
          visible: row.modelData.id !== "separator"
          anchors.fill: parent
          fill: rowFill
          // Act first, close after: closing empties the list, which destroys this very row
          // and the handler running in it.
          onClicked: {
            root.chosen(row.modelData, root.item)
            root.item = null
          }

          // A dot marks what is on: the focused window, a pinned app, one that opens at login.
          Rectangle {
            visible: row.modelData.checked === true
            x: root.look.padding
            anchors.verticalCenter: parent.verticalCenter
            width: root.look.indicator * 1.5
            height: width
            radius: width / 2
            color: root.tokens.color.island_text
          }

          Label {
            x: root.look.padding * 2 + root.look.indicator * 1.5
            width: parent.width - x - root.look.padding
            anchors.verticalCenter: parent.verticalCenter
            text: row.modelData.label ?? ""
            elide: Text.ElideRight
          }
        }
      }
    }
  }
}
