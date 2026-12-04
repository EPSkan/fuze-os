import QtQuick
import qs.Commons
import "media.js" as MediaModel
import "model.js" as Model

// The playing track, as a card: its art large on the left, the title, the artist and the controls
// beside it, then where it is as a thin line between the time played and the time left (click or
// drag it to seek).
Item {
  id: root

  required property var tokens
  readonly property var player: Media.player

  implicitWidth: tokens.island.notification_width
  implicitHeight: art.height + tokens.island.gap / 2 + progress.height + times.height

  // MPRIS sends no position updates while playing: ask for one every second, only while shown.
  Timer {
    running: root.player?.isPlaying ?? false
    interval: 1000
    repeat: true
    onTriggered: root.player?.positionChanged()
  }

  Artwork {
    id: art
    tokens: root.tokens
    source: Media.artwork
    size: root.tokens.island.media_artwork
  }

  Column {
    anchors.left: art.right
    anchors.leftMargin: root.tokens.island.gap
    anchors.right: parent.right
    anchors.verticalCenter: art.verticalCenter

    Label {
      width: parent.width
      elide: Text.ElideRight
      text: root.player?.trackTitle ?? ""
      font.weight: Font.DemiBold
    }

    Label {
      width: parent.width
      elide: Text.ElideRight
      text: root.player?.trackArtist || root.player?.identity || ""
      color: root.tokens.color.island_text_dim
    }

    Row {
      x: -root.tokens.island.gap / 2

      IconButton {
        anchors.verticalCenter: parent.verticalCenter
        tokens: root.tokens
        icon: "previous"
        iconSize: root.tokens.icon.small
        active: root.player?.canGoPrevious ?? false
        onClicked: root.player.previous()
      }

      IconButton {
        anchors.verticalCenter: parent.verticalCenter
        tokens: root.tokens
        icon: root.player?.isPlaying ? "pause" : "play"
        iconSize: root.tokens.icon.medium
        active: root.player?.canTogglePlaying ?? false
        onClicked: root.player.togglePlaying()
      }

      IconButton {
        anchors.verticalCenter: parent.verticalCenter
        tokens: root.tokens
        icon: "next"
        iconSize: root.tokens.icon.small
        active: root.player?.canGoNext ?? false
        onClicked: root.player.next()
      }
    }
  }

  Slider {
    id: progress
    anchors.top: art.bottom
    anchors.topMargin: root.tokens.island.gap / 2
    width: parent.width
    height: root.tokens.slider.height * 2
    tokens: root.tokens
    thickness: Math.max(1, root.tokens.slider.height / 2)
    enabled: root.player?.canSeek ?? false
    value: Model.sliderValue(root.player?.position ?? 0, root.player?.length ?? 0)
    onMoved: value => root.player.position = value * root.player.length
  }

  Item {
    id: times
    anchors.top: progress.bottom
    width: parent.width
    height: played.implicitHeight
    visible: (root.player?.length ?? 0) > 0

    Label {
      id: played
      text: MediaModel.clock(root.player?.position ?? 0)
      color: root.tokens.color.island_text_dim
      font.pixelSize: root.tokens.font.px.caption
      font.features: { "tnum": 1 }
    }

    Label {
      anchors.right: parent.right
      text: `-${MediaModel.clock((root.player?.length ?? 0) - (root.player?.position ?? 0))}`
      color: root.tokens.color.island_text_dim
      font.pixelSize: root.tokens.font.px.caption
      font.features: { "tnum": 1 }
    }
  }
}
