import QtQuick
import QtQuick.Shapes
import qs.Commons

// The curve that joins the screen's top edge to a flank of the island, so the island reads as
// cut from the edge rather than stuck under it. Placed against the left flank; mirrored, against
// the right one.
Shape {
  id: root

  readonly property var tokens: Settings.theme
  required property color fill
  property bool mirrored: false
  readonly property real side: tokens.island.ear

  width: side
  height: side
  antialiasing: true
  preferredRendererType: Shape.CurveRenderer
  transform: Scale { origin.x: root.side / 2; xScale: root.mirrored ? -1 : 1 }

  ShapePath {
    fillColor: root.fill
    strokeColor: "transparent"
    startX: 0; startY: 0
    PathArc { x: root.side; y: root.side; radiusX: root.side; radiusY: root.side }
    PathLine { x: root.side; y: 0 }
    PathLine { x: 0; y: 0 }
  }
  ShapePath {
    fillColor: "transparent"
    strokeColor: root.tokens.color.island_edge
    strokeWidth: root.tokens.island.edge
    startX: 0; startY: 0
    PathArc { x: root.side; y: root.side; radiusX: root.side; radiusY: root.side }
  }
}
