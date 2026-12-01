pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io

// Every settings domain, merged, as the fuze command exports it. Reloaded on `fuze config set`.
Singleton {
  id: root

  property var all: ({})
  readonly property var theme: all.theme ?? ({})
  readonly property bool ready: all.theme !== undefined
  // Every animation's duration is multiplied by it.
  readonly property real pace: theme.animation?.pace ?? 0
  // What moves or resizes (springs, slides, bounces) takes this one instead. Animations off is
  // reduced motion: all of that ends at once, and only fades and colour changes are left.
  readonly property real motion: theme.animation?.enabled ? pace : 0

  function reload() {
    exporter.running = true
  }

  Process {
    id: exporter
    command: ["fuze", "config", "export", "--format", "qml"]
    running: true
    stdout: StdioCollector {
      onStreamFinished: root.all = JSON.parse(text)
    }
  }
}
