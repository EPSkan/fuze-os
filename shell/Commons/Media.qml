pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Services.Mpris
import "../Island/media.js" as MediaModel

// The player the island follows, among every MPRIS player (Spotify, browsers, video players).
Singleton {
  id: root

  property string lastPlayed: ""
  readonly property var player: {
    const players = Mpris.players.values
    const picked = MediaModel.pickPlayer(players.map(player => ({
      dbusName: player.dbusName,
      isPlaying: player.isPlaying,
      title: player.trackTitle,
    })), lastPlayed)
    return picked ? players.find(player => player.dbusName === picked.dbusName) : null
  }

  // The art the shell shows, always a local file or inline data: an https address is fetched into
  // the cache by `fuze media artwork` (ADR 0046). The art before stays until the next is there.
  readonly property string artUrl: player?.trackArtUrl ?? ""
  readonly property string trackKey: `${player?.trackTitle ?? ""}\n${player?.trackArtist ?? ""}`
  property string artwork: ""
  onArtUrlChanged: resolve()
  onTrackKeyChanged: resolve()

  function resolve() {
    if (!MediaModel.webArtwork(artUrl)) {
      artwork = MediaModel.artworkSource(artUrl, trackKey)
      return
    }
    fetch.running = false
    fetch.command = ["fuze", "media", "artwork", artUrl]
    fetch.running = true
  }

  // A fetch cut short by the next track ends too: only a path, or a failure while none runs, counts.
  Process {
    id: fetch
    stdout: StdioCollector {
      onStreamFinished: if (text.trim()) root.artwork = MediaModel.artworkSource(`file://${text.trim()}`, root.trackKey)
    }
    onExited: code => {
      if (code !== 0 && !running)
        root.artwork = ""
    }
  }

  function remember() {
    if (player?.isPlaying)
      lastPlayed = player.dbusName
  }

  onPlayerChanged: Qt.callLater(remember)

  Connections {
    target: root.player

    function onIsPlayingChanged() {
      root.remember()
    }
  }
}
