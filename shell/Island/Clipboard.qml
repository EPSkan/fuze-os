import QtQuick
import Quickshell.Io
import "control.js" as Control
import "model.js" as Model

// The clipboard history the field lists while the clipboard is open: read from `fuze clipboard`
// each time it opens, filtered by what is typed.
Item {
  id: root

  property bool open: false
  property string query: ""
  property var entries: []
  readonly property var found: entries.filter(entry => Model.contains(entry.preview, query))
  readonly property var rows: found.map(entry => ({
    label: entry.preview.replace(/\s+/g, " ").trim(),
    icon: entry.preview.startsWith("[[ binary data") ? "image" : "document",
    removable: true,
  }))
  signal used()

  onOpenChanged: if (open) listing.running = true

  Process {
    id: listing
    command: ["fuze", "clipboard", "list"]
    stdout: StdioCollector { onStreamFinished: root.entries = Control.parse(text, []) }
  }

  Process {
    id: action
    property bool using: false
    onExited: code => {
      if (code === 0 && using) root.used()
      else listing.running = true
    }
  }

  function run(args, using) {
    action.using = using
    action.command = ["fuze", "clipboard"].concat(args)
    action.running = true
  }

  function use(index) { run(["use", String(found[index].id)], true) }
  function remove(index) { run(["delete", String(found[index].id)], false) }
}
