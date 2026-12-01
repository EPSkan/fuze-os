pragma ComponentBehavior: Bound

import QtQuick
import qs.Commons
import "../Commons/shape.js" as Shape

// Spotlight, after the "apple-spotlight" component (21st.dev), motion for motion: a search field
// whose shortcut buttons bud out of its end under the pointer, through a liquid blur-and-cut
// layer; typing grows the results under the field. Every length is the component's, in its CSS
// pixels, times `unit`; springs are Motion's (SpringValue).
FocusScope {
  id: root

  required property var tokens
  property real unit: 1
  // How far apart two outlines still melt, in the component's pixels: its filter's 10 px blur
  // (Commons/goo.frag), under the 16 px gap the buttons rest at.
  property real gooReach: 13.5
  property string placeholder: "Search"
  // The glyph at the field's start: what the field searches.
  property string glyph: "search"
  // The results show before anything is typed (the clipboard history), and the shortcuts stay in.
  property bool browsing: false
  // [{ label, icon }]
  property var shortcuts: []
  // [{ label, description, icon, drawing, removable }]: what the parent found for `query`.
  property var results: []
  property alias query: input.text
  // Whether the field takes the keyboard. The field stays as it is: only the caret shows.
  property bool typing: true
  // Shown before the glass while the field rests (the playing track in the bar). At the start,
  // not the end: the field narrows from its end under the pointer.
  property Component leading: null
  // Hides the leading item without destroying it: rebuilt, its picture is decoded again.
  property bool leadingShown: false
  signal fieldClicked()
  signal shortcutActivated(int index)
  signal resultActivated(int index)
  signal resultRemoved(int index)
  signal escapePressed()

  // The row is the component's max-w-3xl; the field fills what the buttons leave (gap-4, size-16).
  property real rowWidth: 768 * unit
  readonly property real buttonSize: 64 * unit
  readonly property real gap: 16 * unit
  readonly property real fieldHeight: 64 * unit
  // The field as drawn, in the Spotlight's coordinates: a click inside it is not a click outside.
  readonly property Item fieldItem: field
  // Closing the launcher under the pointer keeps the buttons in: they come out again on the next
  // hover, not as the field closes.
  property bool held: false
  onTypingChanged: if (!typing) held = hovered
  readonly property bool shortcutsShown: hovered && query === "" && !held && !browsing
  readonly property real fieldTarget: rowWidth - (shortcutsShown ? shortcuts.length * (buttonSize + gap) : 0)
  readonly property bool listing: (query !== "" || browsing) && results.length > 0
  // The results keep the component's proportions around a readable name: its rows are 3.5 names
  // tall (16 px names in 56 px rows) and its list shows 6.9 of them (max-h-96). Scaled with the
  // field instead, a bar-height field gave unreadable names; scaled to readable names, it gave
  // rows twice too tall and four results instead of seven.
  readonly property real nameSize: tokens.font.px.body
  readonly property real rowHeight: nameSize * 3.5
  readonly property real listCap: rowHeight * 6.86
  readonly property real em: nameSize / 16
  readonly property real resultsTarget: listing ? Math.min(list.implicitHeight, listCap) : 0

  property bool hovered: false
  readonly property int hoveredShortcut: buttons.hovered
  property int hoveredResult: -1

  width: rowWidth
  height: field.height

  onQueryChanged: hoveredResult = -1
  // The keyboard moves the hover too.
  onHoveredResultChanged: rowFill.moveTo(rows.itemAt(hoveredResult))

  // At rest the field is plain black, nothing on it: it morphs into whatever the island shows
  // next without words in the way. Its glass, words and track come in under the pointer.
  readonly property bool bare: !typing && !hovered && query === ""
  property real dress: bare ? 0 : 1

  Behavior on dress { NumberAnimation { duration: root.tokens.animation.fade * Settings.pace } }

  onResultsChanged: {
    if (hoveredResult >= results.length)
      hoveredResult = -1
  }

  // The component's onMouseEnter and onMouseLeave on the row: the field, the buttons and the
  // gaps between them, as tall as the field.
  HoverHandler {
    id: rowHover
    margin: root.tokens.island.hover_margin
    onHoveredChanged: {
      root.hovered = hovered
      if (!hovered)
        root.held = false
    }
  }

  // Layout animations: the morph spring.
  SpringValue {
    id: fieldWidth
    to: root.fieldTarget
    spring: root.tokens.animation.spring.morph
    pace: Settings.motion
  }

  // Where the field's left edge is, from its place: 0 at rest; `takeOver` starts it elsewhere.
  SpringValue {
    id: shift
    to: 0
    spring: root.tokens.animation.spring.morph
    pace: Settings.motion
  }

  // The field takes over from another shape (the island coming back to rest): it starts at that
  // shape's place, size and speeds ({ x, width, height }), then flows to its own, so the two read
  // as one.
  function takeOver(x, width, height, speed) {
    shift.jump(x, speed.x)
    shift.go(0)
    fieldWidth.jump(width, speed.width)
    fieldWidth.go(fieldTarget)
    resultsHeight.jump(Math.max(0, height - fieldHeight), speed.height)
    resultsHeight.go(resultsTarget)
  }
  // The field's own speeds, for the shape that takes over from it.
  readonly property real shiftSpeed: shift.velocity
  readonly property real widthSpeed: fieldWidth.velocity
  readonly property real heightSpeed: resultsHeight.velocity

  SpringValue {
    id: resultsHeight
    to: root.resultsTarget
    spring: root.tokens.animation.spring.morph
    pace: Settings.motion
  }

  // Typing changes the results at every key, a hundred times a day and more: the list takes its
  // new height at once. Opening the field still flows.
  onResultsTargetChanged: if (query !== "") resultsHeight.jump(resultsTarget)

  // The liquid necks between the field and the buttons (Commons/Goo.qml), under both. Gone at
  // once when the field hands over to another shape (`active` off), not fading behind it.
  property bool active: true

  Goo {
    visible: root.active
    x: -root.gap * 2
    y: -root.gap * 2
    width: root.width + root.gap * 4
    height: root.height + root.gap * 4
    tokens: root.tokens
    field: field
    circles: buttons
    reach: root.gooReach * root.unit
  }

  // The shortcuts (Commons/Bubbles.qml), out of the field's end: after the narrowed field, in
  // the row's last 4 × (64 + 16) px.
  Bubbles {
    id: buttons

    tokens: root.tokens
    field: field
    edge: root.rowWidth - root.shortcuts.length * (root.buttonSize + root.gap)
    items: root.shortcuts
    shown: root.shortcutsShown
    size: root.buttonSize
    gap: root.gap
    glyph: 28 * root.unit
    pace: Settings.motion
    onActivated: index => root.shortcutActivated(index)
  }

  // The field: rounded as the island's shape that draws it (the clip and the liquid layer follow
  // the same corner), its contents clipped as it resizes. They are laid out once, at the width the field
  // is heading for, as the component's layout animations do: the field uncovers them as it
  // grows, rather than every frame laying them out again (the words of a result were cut
  // shorter, then longer, as it widened).
  Rectangle {
    id: field

    x: shift.value
    width: fieldWidth.value
    height: root.fieldHeight + resultsHeight.value
    radius: Shape.radius(height, root.fieldHeight, root.tokens.radius.large)
    // The bar draws this shape (the island follows it); the field only holds what is on it.
    color: "transparent"
    clip: true

    // px-6, gap-2: the glass, then the text.
    Loader {
      id: start
      x: 16 * root.unit
      y: (root.fieldHeight - height) / 2
      opacity: root.dress * shown
      visible: shown > 0
      enabled: shown === 1
      active: root.leading !== null
      sourceComponent: root.leading

      property real shown: root.leadingShown && root.query === "" ? 1 : 0

      Behavior on shown { NumberAnimation { duration: root.tokens.animation.fade * Settings.pace } }
    }

    Icon {
      id: glass
      x: 24 * root.unit + start.shown * (start.item ? start.x + start.width - 12 * root.unit : 0)
      y: (root.fieldHeight - height) / 2
      opacity: root.dress
      name: root.glyph
      color: root.tokens.color.island_text
      size: 24 * root.unit
    }

    Item {
      x: glass.x + glass.width + 8 * root.unit
      width: root.fieldTarget - x - 24 * root.unit
      height: root.fieldHeight

      // Hidden while typing, unless a result is under the pointer: then its name stands in for
      // what was typed, which hides under it.
      // At rest the field is a button: a click opens it for typing.
      TapHandler {
        enabled: !root.typing
        onTapped: root.fieldClicked()
      }

      SwapText {
        anchors.verticalCenter: parent.verticalCenter
        z: 1
        opacity: root.dress
        visible: root.hoveredResult >= 0 || root.query === ""
        text: root.hoveredShortcut >= 0 ? root.shortcuts[root.hoveredShortcut].label
          : root.hoveredResult >= 0 ? root.results[root.hoveredResult]?.label ?? ""
          : root.placeholder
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
        input.focus: root.typing
        input.enabled: root.typing
        // Under a hovered result's name, as under the component's opaque placeholder.
        input.opacity: root.hoveredResult >= 0 ? 0 : 1

        Keys.onEscapePressed: root.escapePressed()
        Keys.onDownPressed: root.hoveredResult = Math.min(root.results.length - 1, root.hoveredResult + 1)
        Keys.onUpPressed: root.hoveredResult = Math.max(0, root.hoveredResult - 1)
        onAccepted: if (root.results.length > 0) root.resultActivated(Math.max(0, root.hoveredResult))
      }
    }

    // The list, without the component's border-t: the field and its results read as one card.
    // px-2 py-2, at most max-h-96, scrolling past it.
    Flickable {
      y: root.fieldHeight
      width: root.fieldTarget
      height: Math.min(list.implicitHeight, root.listCap)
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

        x: 8 * root.em
        width: parent.width - 16 * root.em
        topPadding: 8 * root.em
        bottomPadding: 8 * root.em

        Repeater {
          id: rows

          model: root.results

          HoverRow {
            id: row

            required property var modelData
            required property int index
            readonly property bool lifted: root.hoveredResult === index

            fill: rowFill
            bottomRadius: index === root.results.length - 1 ? root.tokens.radius.large : root.tokens.radius.small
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
}
