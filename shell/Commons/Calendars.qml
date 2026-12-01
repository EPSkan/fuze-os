pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io
import "../Island/control.js" as Control

Singleton {
  id: root
  property var data: ({ events: [], accounts: [] })
  property bool failed: false
  property int activeViews: 0
  readonly property int reloadIntervalMs: 60000
  readonly property bool loading: refresh.running

  function reload() { if (!listing.running) listing.running = true }
  function synchronize() { reload(); if (!refresh.running) refresh.running = true }

  Process {
    id: listing
    command: ["fuze", "calendar", "list", "--json"]
    property string output: ""
    stdout: StdioCollector { onStreamFinished: listing.output = text }
    onExited: code => {
      if (code !== 0) root.failed = true
      if (code === 0) root.data = Control.parse(output, root.data)
    }
  }
  Process {
    id: refresh
    command: ["fuze", "accounts", "sync", "--if-stale", "--json"]
    onExited: code => { root.failed = code !== 0; root.reload() }
  }
  Timer {
    interval: root.reloadIntervalMs
    repeat: true
    running: root.activeViews > 0
    onTriggered: root.reload()
  }
}
