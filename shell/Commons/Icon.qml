import QtQuick
import QtQuick.Shapes
import "glyphs.js" as Glyphs

// A vector glyph from glyphs.js, drawn as a path: no icon theme, no image file. It is centred on
// its grid, where Phosphor places each glyph optically, so a family (the Wi-Fi strengths, the
// speaker levels) keeps its common base; the stroke is set in a 24-unit box whatever the grid, so
// weights stay comparable.
Item {
  id: root

  // Centred by its parent, it keeps the fraction of a pixel: rounded, it would step by a pixel
  // while what it sits in grows smoothly, and shake.
  anchors.alignWhenCentered: false

  required property string name
  // A theme color string, in Qt's order ("#aarrggbb") as Settings gives it.
  required property string color
  property real size: 16

  readonly property var glyph: Glyphs.glyphs[name] ?? ({ d: "", vb: 18 })
  readonly property real viewBox: glyph.vb ?? 18
  readonly property real unit: size / viewBox

  implicitWidth: size
  implicitHeight: size

  Shape {
    id: shape

    width: root.viewBox
    height: root.viewBox
    scale: root.unit
    transformOrigin: Item.TopLeft
    x: (root.width - root.size) / 2
    y: (root.height - root.size) / 2
    antialiasing: true
    preferredRendererType: Shape.CurveRenderer

    ShapePath {
      strokeColor: root.color
      fillColor: "transparent"
      strokeWidth: (root.glyph.stroke ?? Settings.theme.icon.stroke) * root.viewBox / 24
      capStyle: ShapePath.RoundCap
      joinStyle: ShapePath.RoundJoin
      PathSvg { path: root.glyph.d ?? "" }
    }
    ShapePath {
      strokeColor: Qt.alpha(root.color, Settings.theme.icon?.dim ?? 0)
      fillColor: "transparent"
      strokeWidth: (root.glyph.stroke ?? Settings.theme.icon.stroke) * root.viewBox / 24
      capStyle: ShapePath.RoundCap
      joinStyle: ShapePath.RoundJoin
      PathSvg { path: root.glyph.dim ?? "" }
    }
    ShapePath {
      strokeColor: "transparent"
      fillColor: root.color
      // SVG's rule, as the paths were drawn for and as Settings fills them.
      fillRule: ShapePath.WindingFill
      PathSvg { path: root.glyph.f ?? "" }
    }
  }
}
