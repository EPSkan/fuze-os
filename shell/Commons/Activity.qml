pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io

// Something the system does that takes a while (an app installing, a download), told by `fuze`
// (IPC "activity") and shown by the island until it ends: its title, and how far it is once
// that is known. Only then can it be cancelled: the answer to its next progress says so, and
// pacman, which never tells how far it is, is never stopped halfway.
Singleton {
  id: root

  property string title: ""
  // 0 to 1; below 0 while unknown (pacman tells nothing until it is done).
  property real done: -1
  property bool cancelled: false
  readonly property bool active: title !== ""

  function cancel(): void {
    cancelled = true
    title = ""
  }

  IpcHandler {
    target: "activity"

    function start(title: string): void {
      root.title = title
      root.done = -1
      root.cancelled = false
    }

    function progress(value: real): bool {
      root.done = value
      return root.cancelled
    }

    function finish(): void {
      root.title = ""
    }
  }
}
