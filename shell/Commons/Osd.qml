pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Services.Pipewire
import "../Island/model.js" as Model
import "../Island/status.js" as Status

// A level that just changed (volume, brightness), shown by the island for a moment, and set from
// it. Volume is watched on the default output; brightness is asked for by the brightness keys
// (IPC "osd"). While the pointer holds the level (`pinned`), it stays.
Singleton {
  id: root

  property string kind: ""
  property real level: 0
  property bool muted: false
  property bool pinned: false
  readonly property bool visible: kind !== ""
  readonly property var sink: Pipewire.defaultAudioSink
  // A brightness asked for while brightnessctl still runs: sent when it is done, so a drag
  // starts one process at a time and ends on the last level. Read and set on the brightness keys'
  // curve (binds.lua), so the slider and the keys agree on what 50% is.
  property real pendingBrightness: -1

  function show(newKind, newLevel, newMuted) {
    kind = newKind
    level = Math.max(0, Math.min(1, newLevel))
    muted = newMuted
    hold.restart()
  }

  function setVolume(value) {
    if (!sink?.audio)
      return
    sink.audio.muted = false
    sink.audio.volume = value
  }

  function setBrightness(value) {
    show("brightness", value, false)
    pendingBrightness = value
    if (!brightness.running)
      sendBrightness()
  }

  function sendBrightness() {
    brightness.command = ["brightnessctl", "-m", "-e4", "-n2", "set", Math.round(pendingBrightness * 100) + "%"]
    pendingBrightness = -1
    brightness.running = true
  }

  onPinnedChanged: if (!pinned) hold.restart()

  PwObjectTracker {
    objects: [root.sink]
  }

  // Pipewire reports the volume once when the shell starts tracking the output: that first value
  // is no change, so it shows nothing and plays nothing.
  property string heard: ""
  property real heardLevel: 0

  function heardVolume() {
    const now = `${sink.audio.volume} ${sink.audio.muted}`
    if (heard !== "" && heard !== now) {
      show("volume", sink.audio.volume, sink.audio.muted)
      if (Status.volumeMaxed(heardLevel, sink.audio.volume))
        Quickshell.execDetached(["fuze", "sound", "play", "loud"])
    }
    heard = now
    heardLevel = sink.audio.volume
  }

  onSinkChanged: {
    heard = ""
    Qt.callLater(() => { if (sink?.audio) heardVolume() })
  }

  Connections {
    target: root.sink?.audio ?? null

    function onVolumeChanged() {
      root.heardVolume()
    }

    function onMutedChanged() {
      root.heardVolume()
    }
  }

  Process {
    id: brightness
    command: ["brightnessctl", "-m", "-e4"]
    stdout: StdioCollector {
      onStreamFinished: {
        const value = Model.parseBrightness(text)
        if (value >= 0 && root.pendingBrightness < 0)
          root.show("brightness", value, false)
      }
    }
    onExited: if (root.pendingBrightness >= 0) root.sendBrightness()
  }

  IpcHandler {
    target: "osd"

    function brightness(): void {
      brightness.command = ["brightnessctl", "-m", "-e4"]
      brightness.running = true
    }
  }

  Timer {
    id: hold
    interval: Settings.theme.island?.osd_hold ?? 0
    onTriggered: if (!root.pinned) root.kind = ""
  }
}
