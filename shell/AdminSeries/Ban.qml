import QtQuick
import QtQuick.Effects
import QtQuick.Shapes
import Quickshell.Widgets
import qs.Commons

// The lock screen's ban (ADR 0073), as the Admin Series reveals a cheater's: the account's picture
// gone gray on the sanction card, the BANNED label over it, how long the ban lasts in large
// outlined capitals, and the wrong passwords that earned it.
Item {
  id: root

  required property var tokens
  property string picture: ""
  // pam_faillock's rules (ban.js).
  property var rules: ({ deny: 0, unlockTime: 0 })
  readonly property var look: tokens.admin_series
  readonly property int minutes: Math.ceil(rules.unlockTime / 60)

  implicitWidth: card.width
  implicitHeight: card.height + look.label_rise

  ClippingRectangle {
    id: card

    y: root.look.label_rise
    width: content.implicitWidth + 2 * root.look.card_padding
    height: content.implicitHeight + 2 * root.look.card_padding
    radius: root.look.card_radius
    color: root.tokens.color.sanction

    Repeater {
      model: Math.ceil(card.width / root.look.grid)

      Rectangle {
        required property int index
        x: (index + 1) * root.look.grid - root.look.grid_line
        width: root.look.grid_line
        height: card.height
        color: root.tokens.color.sanction_grid
      }
    }

    Repeater {
      model: Math.ceil(card.height / root.look.grid)

      Rectangle {
        required property int index
        y: (index + 1) * root.look.grid - root.look.grid_line
        width: card.width
        height: root.look.grid_line
        color: root.tokens.color.sanction_grid
      }
    }

    Row {
      id: content

      anchors.centerIn: parent
      spacing: root.look.card_padding

      ClippingRectangle {
        width: root.look.picture
        height: width
        radius: root.look.picture_radius
        color: root.tokens.color.sanction_grid

        Image {
          anchors.fill: parent
          source: root.picture ? `file://${root.picture}` : ""
          sourceSize.width: width
          sourceSize.height: height
          fillMode: Image.PreserveAspectCrop
          layer.enabled: true
          layer.effect: MultiEffect { saturation: -1 }
        }
      }

      Column {
        anchors.verticalCenter: parent.verticalCenter

        // Outlined as the thumbnails' words are: the outline drawn first, the white over it.
        Shape {
          id: length

          readonly property real outline: root.look.edge
          // The capitals' own height, without the line's room for accents and descenders.
          readonly property real capitalsTop: outline - metrics.tightBoundingRect.y - capitals.ascent

          width: metrics.advanceWidth + 2 * outline
          height: metrics.tightBoundingRect.height + 2 * outline
          preferredRendererType: Shape.CurveRenderer

          ShapePath {
            strokeColor: root.tokens.color.sanction_ink
            strokeWidth: 2 * length.outline
            fillColor: root.tokens.color.sanction_ink
            joinStyle: ShapePath.RoundJoin
            PathText { x: length.outline; y: length.capitalsTop; text: metrics.text; font: metrics.font }
          }

          ShapePath {
            strokeColor: "transparent"
            fillColor: root.tokens.color.label_ink
            PathText { x: length.outline; y: length.capitalsTop; text: metrics.text; font: metrics.font }
          }
        }

        FontMetrics {
          id: capitals
          font: metrics.font
        }

        TextMetrics {
          id: metrics
          font.family: root.tokens.font.display
          font.pixelSize: root.tokens.font.px.sanction
          font.weight: Font.Black
          text: I18n.trn("{count} minute", "{count} minutes", root.minutes).toUpperCase()
        }

        Label {
          x: length.outline
          text: I18n.trn("{count} wrong password", "{count} wrong passwords", root.rules.deny)
          color: root.tokens.color.sanction_ink
          font.pixelSize: root.tokens.font.px.title2
          font.weight: Font.DemiBold
        }
      }
    }
  }

  ThumbnailLabel {
    x: root.look.card_padding
    tokens: root.tokens
    text: I18n.tr("Banned")
  }
}
