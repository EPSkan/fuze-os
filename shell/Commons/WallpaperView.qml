import QtQuick
import QtMultimedia

// One wallpaper filling its parent: a picture or a looping silent video. The desktop and the lock
// screen both draw it. A new one crossfades over the old once it has loaded.
Item {
  id: root

  readonly property var tokens: Settings.theme
  // A picture or a video, from the wallpaper library or Fuze's own.
  property string file: ""
  // "fill", "fit" or "center" (appearance.wallpaper_fit).
  property string fit: "fill"
  // Off, a video holds its first frame: the lock screen blurs it once, not at every frame.
  property bool playing: true
  property Picture shown: first

  anchors.fill: parent

  onFileChanged: {
    const next = shown === first ? second : first
    next.appear.stop()
    next.opacity = 0
    next.file = file
    shown = next
    if (next.ready)
      next.appear.start()
  }

  Component.onCompleted: first.file = file

  Rectangle {
    anchors.fill: parent
    color: root.tokens.brand.paper
  }

  Picture {
    id: first
  }

  Picture {
    id: second
  }

  component Picture: Item {
    id: picture

    property string file: ""
    readonly property bool video: /\.(mp4|webm|mkv|mov)$/i.test(file)
    // Loaded or failed: a picture fading in before it has loaded would fade in nothing.
    readonly property bool ready: file === "" || (video ? movie.hasVideo || movie.error !== MediaPlayer.NoError
      : still.status === Image.Ready || still.status === Image.Error)
    property alias appear: appear

    anchors.fill: parent
    z: root.shown === picture ? 1 : 0

    onReadyChanged: if (ready && root.shown === picture) appear.start()

    NumberAnimation {
      id: appear
      target: picture
      property: "opacity"
      to: 1
      duration: root.tokens.animation.wallpaper * Settings.pace
      easing.type: Easing.BezierSpline
      easing.bezierCurve: root.tokens.animation.curve.in_out.concat([1, 1])
      // The one underneath lets its picture or video go, unless a newer one came over this meanwhile.
      onFinished: if (root.shown === picture) (picture === first ? second : first).file = ""
    }

    Image {
      id: still
      anchors.fill: parent
      visible: picture.file !== "" && !picture.video
      source: visible ? "file://" + picture.file : ""
      asynchronous: true
      // A changed picture keeps its path: read it again rather than the cached one.
      cache: false
      sourceSize.width: width
      sourceSize.height: height
      fillMode: ({ fit: Image.PreserveAspectFit, center: Image.Pad })[root.fit] ?? Image.PreserveAspectCrop
    }

    Video {
      id: movie
      anchors.fill: parent
      visible: picture.video
      source: picture.video ? "file://" + picture.file : ""
      autoPlay: true
      loops: MediaPlayer.Infinite
      muted: true
      onPlaybackStateChanged: if (!root.playing && playbackState === MediaPlayer.PlayingState) pause()
      fillMode: ({ fit: VideoOutput.PreserveAspectFit, center: VideoOutput.Stretch })[root.fit]
        ?? VideoOutput.PreserveAspectCrop
    }
  }
}
