pragma Singleton

import QtQuick
import Quickshell
import Quickshell.Io
import "app-icons.js" as Icons

Singleton {
  id: root

  // A filtered icon theme (theme.rs) has its app drawings in gray or Fuze's red, by fuze-app-icons.
  readonly property string directory: `${Quickshell.env("FUZE_PATH")}/app-icons${/-(mono|fuze)$/.exec(Settings.theme.icons?.name ?? "")?.[0] ?? ""}`
  property var names: new Set()

  // The pack's drawing, else the icon the app declares: a name, never a path cut to its file.
  function source(entry) {
    const name = Icons.drawingName(entry, names)
    if (name)
      return `file://${directory}/${name}.svg`
    const declared = entry.icon ?? ""
    return declared && !declared.includes("/") ? Quickshell.iconPath(declared, true) : ""
  }

  function forApp(names, carried) {
    return source(Icons.entryNamed(names, name => DesktopEntries.heuristicLookup(name), carried))
  }

  FileView {
    path: `${root.directory}/names`
    watchChanges: true
    onFileChanged: reload()
    onLoaded: root.names = new Set(text().split("\n").filter(name => name))
  }
}
