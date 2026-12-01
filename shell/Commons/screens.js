// How the shell names a screen for the entries stored per screen, as `fuze displays` does:
// twin screens (same description, as the outputs of a VM) go by connector alone.

// The screen called `name`, as { name, description }, among `monitors` (each { name, description }).
function identity(name, monitors) {
  const description = monitors.find(monitor => monitor.name === name)?.description ?? ""
  const twins = monitors.filter(monitor => monitor.description === description).length
  return { name, description: twins > 1 ? "" : description }
}

if (typeof module !== "undefined") module.exports = { identity }
