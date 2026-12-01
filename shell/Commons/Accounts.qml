pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io

// The people's accounts, as `fuze users list` gives them: the login screen offers them, the lock
// screen names the one it locks.
Singleton {
  id: root

  property var list: []
  readonly property var me: list.find(account => account.me) ?? null

  function reload() {
    lister.running = true
  }

  Process {
    id: lister
    command: ["fuze", "users", "list"]
    running: true
    stdout: StdioCollector {
      onStreamFinished: root.list = JSON.parse(text)
    }
  }
}
