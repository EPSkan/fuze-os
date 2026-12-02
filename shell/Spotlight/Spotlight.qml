pragma ComponentBehavior: Bound

import QtQuick
import qs.Commons

// The island's search: a field, and under it what the parent found for what is typed. The
// lengths around the field are in sixty-fourths of its height, times `unit`.
FocusScope {
  id: root

  required property var tokens
  property real unit: 1
  property string placeholder: "Search"
  // The glyph at the field's start: what the field searches.
  property string glyph: "search"
  // The results show before anything is typed (the clipboard history).
  property bool browsing: false
  // [{ label, description, icon, drawing, removable }]: what the parent found for `query`.
  property var results: []
  property alias query: input.text
  // The most the list may take under the field: past it, it scrolls.
  property real room: listCap
  signal resultActivated(int index)
  signal resultRemoved(int index)
  signal escapePressed()

  readonly property real fieldHeight: 64 * unit
  readonly property bool listing: (query !== "" || browsing) && results.length > 0
  // A row is 3.5 names tall and the list shows 6.9 of them, around a readable name: scaled with
  // the field instead, a bar-height field gave unreadable names.
  readonly property real nameSize: tokens.font.px.body
  readonly property real rowHeight: nameSize * 3.5
  readonly property real listCap: rowHeight * 6.86
  readonly property real em: nameSize / 16

  property int hoveredResult: -1

  implicitHeight: fieldHeight + (listing ? scroller.height : 0)

  onQueryChanged: hoveredResult = -1
  // The keyboard moves the hover too.
  onHoveredResultChanged: rowFill.moveTo(rows.itemAt(hoveredResult))

  onResultsChanged: {
    if (hoveredResult >= results.length)
      hoveredResult = -1
  }

  Rectangle {
    width: root.width
    height: root.fieldHeight
    radius: root.tokens.radius.medium
    color: root.tokens.color.island_highlight

    Icon {
      id: glass
      x: 24 * root.unit
      anchors.verticalCenter: parent.verticalCenter
      name: root.glyph
      color: root.tokens.color.island_text
      size: 24 * root.unit
    }

    Item {
      x: glass.x + glass.width + 8 * root.unit
      width: parent.width - x - 24 * root.unit
      height: parent.height

      // Hidden while typing, unless a result is under the pointer: then its name stands in for
      // what was typed, which hides under it.
      SwapText {
        anchors.verticalCenter: parent.verticalCenter
        z: 1
        visible: root.hoveredResult >= 0 || root.query === ""
        text: root.hoveredResult >= 0 ? root.results[root.hoveredResult]?.label ?? "" : root.placeholder
        color: root.hoveredResult >= 0 ? root.tokens.color.island_text : root.tokens.color.island_text_dim
        family: root.tokens.font.ui
        pixelSize: root.tokens.font.px.body
        travel: 10 * root.unit
        blur: 5 * root.unit
        duration: root.tokens.animation.quick * Settings.pace
      }

      Field {
        id: input

        anchors.fill: parent
        color: "transparent"
        input.anchors.leftMargin: 0
        input.anchors.rightMargin: 0
        input.focus: true
        // Under a hovered result's name.
        input.opacity: root.hoveredResult >= 0 ? 0 : 1

        Keys.onEscapePressed: root.escapePressed()
        Keys.onDownPressed: root.hoveredResult = Math.min(root.results.length - 1, root.hoveredResult + 1)
        Keys.onUpPressed: root.hoveredResult = Math.max(0, root.hoveredResult - 1)
        onAccepted: if (root.results.length > 0) root.resultActivated(Math.max(0, root.hoveredResult))
      }
    }
  }

  Flickable {
    id: scroller

    y: root.fieldHeight
    width: root.width
    height: Math.min(list.implicitHeight, root.listCap, root.room)
    visible: root.listing
    contentHeight: list.implicitHeight
    boundsBehavior: Flickable.StopAtBounds
    clip: true

    RowFill {
      id: rowFill
      onRowChanged: root.hoveredResult = row ? row.index : -1
    }

    Column {
      id: list

      width: parent.width
      topPadding: 8 * root.em

      Repeater {
        id: rows

        model: root.results

        HoverRow {
          id: row

          required property var modelData
          required property int index
          readonly property bool lifted: root.hoveredResult === index

          fill: rowFill
          width: list.width
          height: root.rowHeight
          onClicked: root.resultActivated(row.index)

          // size-8 box, a 24 px glyph (or the app's drawing), gap-3, the two lines.
          Item {
            id: mark
            x: 8 * root.em
            anchors.verticalCenter: parent.verticalCenter
            width: 32 * root.em
            height: width

            Image {
              id: appDrawing
              anchors.fill: parent
              source: row.modelData.drawing ?? ""
              sourceSize.width: width * 2
              sourceSize.height: height * 2
            }

            Icon {
              anchors.centerIn: parent
              visible: appDrawing.status !== Image.Ready && (row.modelData.icon ?? "") !== ""
              name: row.modelData.icon ?? ""
              color: root.tokens.color.island_text
              size: 24 * root.em
            }

          }

          Column {
            id: lines
            anchors.verticalCenter: parent.verticalCenter
            anchors.left: mark.right
            anchors.leftMargin: 12 * root.em
            anchors.right: remove.visible ? remove.left : parent.right
            anchors.rightMargin: 8 * root.em

            Label {
              width: parent.width
              text: row.modelData.label
              elide: Text.ElideRight
              font.weight: Font.Medium
            }

            Label {
              width: parent.width
              visible: text !== ""
              text: row.modelData.description ?? ""
              elide: Text.ElideRight
              color: root.tokens.color.island_text_dim
              font.pixelSize: root.tokens.font.px.caption
            }
          }

          IconButton {
            id: remove
            anchors.right: parent.right
            anchors.rightMargin: 8 * root.em
            anchors.verticalCenter: parent.verticalCenter
            visible: row.lifted && (row.modelData.removable ?? false)
            tokens: root.tokens
            icon: "trash"
            iconSize: 20 * root.em
            onClicked: root.resultRemoved(row.index)
          }
        }
      }
    }
  }
}
