import AppKit
import FuzeDisplay

/// The Mac side of Fuze OS, with one VM output per selected Mac screen.
@MainActor final class Launcher: NSObject, NSApplicationDelegate, NSWindowDelegate {
    private var client: DisplayClient?
    private var consoles: [Console] = []
    private let run: String?
    private var machine: VirtualMachine?
    private var shuttingDown = false
    private var machineEnded = false
    private var starting = false
    private var desktopReady = false
    private var receivedDesktop = false
    private var configuration: VMConfiguration?
    private var theme: LauncherTheme?
    private var preparation: PreparationWindow?
    private var preferencesVisible = false
    private var statusItem: NSStatusItem?
    private var windows: [NSWindow] = []
    private var activeOutputs: [Int] = []
    private var screenAssignments: [String: Int] = [:]
    /// One view per console for the whole run: it keeps listening while its screen is away.
    private var views: [UInt32: OutputView] = [:]
    /// Points to guest pixels: 1 keeps software rendering fast, 2 is sharp on Retina screens.
    // One density keeps QEMU's shared pointer coordinates consistent across outputs.
    private let scale: CGFloat
    /// Names (or parts of names) of the Mac screens to use; empty: all of them.
    private let only: [String]

    private let sharing = ServiceSharing()
    private var link: GuestLink?
    private lazy var capture = KeyboardCapture { NSApp.keyWindow?.contentView as? OutputView }

    /// `run`: the VM's directory, with QEMU's control socket and the guest's layout port.
    init(run: String?, scale: CGFloat, only: [String]) {
        self.run = run
        self.only = only
        self.scale = scale
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        installMenu()
        NotificationCenter.default.addObserver(
            forName: NSApplication.didChangeScreenParametersNotification, object: nil, queue: .main
        ) { [weak self] _ in MainActor.assumeIsolated { self?.screensChanged() } }
        if run != nil { start(); return }
        do {
            let theme = try LauncherTheme.load()
            self.theme = theme
            preparation = PreparationWindow(theme: theme)
            preparation?.delegate = self
            configuration = VMConfiguration(hostCPUs: ProcessInfo.processInfo.processorCount,
                hostMemory: ProcessInfo.processInfo.physicalMemory, primaryScreen: HostScreen.connected.first?.id ?? "")
            let directory = try VirtualMachine.personalDirectory()
            if let saved = try VMConfiguration.load(from: directory) {
                configuration = saved
                try saved.validate(hostCPUs: ProcessInfo.processInfo.processorCount,
                                   hostMemory: ProcessInfo.processInfo.physicalMemory)
                start()
            } else {
                openSettings()
            }
        } catch { showError(error); openSettings() }
    }

    private func start() {
        guard !starting, machine?.isRunning != true else { return }
        starting = true
        placePreparation()
        if let preparation, let theme {
            do { preparation.contentView = try BootView(theme: theme) }
            catch { showError(error); starting = false; return }
        }
        preparation?.makeKeyAndOrderFront(nil)
        Task { [self] in
            defer { starting = false }
            do {
                let directory: URL
                if let run {
                    directory = URL(fileURLWithPath: run)
                } else {
                    let bundle = Bundle.main
                    guard let resources = bundle.resourceURL, let executable = bundle.executableURL else {
                        throw VMError.missingResource("Contents")
                    }
                    let machine = VirtualMachine(
                        resources: resources.appendingPathComponent("vm"),
                        executable: executable.deletingLastPathComponent().appendingPathComponent("qemu-system-aarch64"),
                        directory: try VirtualMachine.personalDirectory(),
                        hostCPUs: ProcessInfo.processInfo.processorCount,
                        hostMemory: ProcessInfo.processInfo.physicalMemory, configuration: configuration)
                    self.machine = machine
                    try await machine.start()
                    machine.onExit = { [weak self, weak machine] status in
                        guard let self else { return }
                        self.machineEnded = true
                        if status != 0 {
                            self.showError(VMError.startupFailed((try? machine?.diagnostics()) ?? ""))
                        }
                        NSApp.terminate(nil)
                    }
                    directory = machine.directory
                }
                let client = try DisplayClient(qmpPath: directory.appendingPathComponent("qmp.sock").path)
                self.client = client
                link = try GuestLink(socketPath: directory.appendingPathComponent("link.sock").path)
                link?.onReady = { [weak self] ready in
                    guard let self else { return }
                    self.desktopReady = ready
                    if ready {
                        self.place()
                        if NSApp.isActive && !self.preferencesVisible { self.returnToDesktop() }
                    }
                    else {
                        self.views.values.forEach { $0.resetFrame() }
                        self.windows.forEach { $0.orderOut(nil); $0.alphaValue = 0 }
                        if !self.preferencesVisible, let theme = self.theme { self.preparation?.contentView = try? BootView(theme: theme) }
                        if NSApp.isActive { self.preparation?.makeKeyAndOrderFront(nil) }
                        self.updateCapture()
                    }
                }
                if let machine {
                    sharing.machine = machine
                    link?.onSharingError = { [weak self] error in self?.sharing.guestFailure = error }
                    link?.onServicesChanged = { [weak self] services in self?.sharing.update(services) }
                }
                link?.onOutputsChanged = { [weak self] in self?.revealReadyOutputs() }
                consoles = try client.consoles()
                desktopReady = run != nil
                showDesktop()
                if run == nil {
                    Task { [weak self] in
                        try? await Task.sleep(for: .seconds(120))
                        guard let self, !self.receivedDesktop, self.machine?.isRunning == true, !self.shuttingDown else { return }
                        self.showError(VMError.failed("Le bureau ne répond pas. Tu peux quitter Fuze depuis le menu du Mac."))
                    }
                }
            } catch {
                guard !shuttingDown else { return }
                showError(error)
                if let machine {
                    do { try await machine.stop() }
                    catch {
                        showError(error)
                        return
                    }
                }
                machineEnded = true
                NSApp.terminate(nil)
            }
        }
    }

    private func showError(_ error: Error) {
        let alert = NSAlert()
        alert.messageText = "Fuze"
        alert.informativeText = error.localizedDescription
        alert.alertStyle = .critical
        alert.addButton(withTitle: "Fermer")
        alert.runModal()
    }

    private func showDesktop() {
        NSApp.presentationOptions = desktopReady ? [.autoHideMenuBar, .autoHideDock] : []
        place()
        if !capture.start() {
            FileHandle.standardError.write(
                "fuze-launcher: no Accessibility permission, the Mac keeps Cmd+Tab and its shortcuts\n"
                    .data(using: .utf8)!)
        }
        updateCapture()
        NSApp.activate()
    }

    private func installMenu() {
        let menu = NSMenu()
        let appMenu = NSMenu()
        func item(_ title: String, _ action: Selector, _ key: String = "") {
            let entry = NSMenuItem(title: title, action: action, keyEquivalent: key)
            entry.target = self
            appMenu.addItem(entry)
        }
        item("Réglages…", #selector(openSettings), ",")
        item("Revenir au Mac", #selector(returnToMac), "\t")
        item("Afficher le bureau", #selector(returnToDesktop))
        item("Minimiser", #selector(returnToMac), "m")
        appMenu.addItem(.separator())
        item("Quitter Fuze", #selector(quit), "q")
        let root = NSMenuItem()
        root.submenu = appMenu
        menu.addItem(root)
        NSApp.mainMenu = menu
        // Keys that reach the app (no tap, or the tap let them through) take the same path,
        // Cmd chords included: AppKit never sends a view their key up.
        NSEvent.addLocalMonitorForEvents(matching: [.keyDown, .keyUp, .flagsChanged]) { [weak self] event in
            self?.capture.handle(event) == true ? nil : event
        }
        statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
        statusItem?.button?.image = NSImage(named: NSImage.applicationIconName)
        statusItem?.button?.toolTip = "Fuze"
        statusItem?.menu = appMenu.copy() as? NSMenu
        NotificationCenter.default.addObserver(forName: NSWindow.didBecomeKeyNotification, object: nil, queue: .main) {
            [weak self] _ in MainActor.assumeIsolated { self?.updateCapture() }
        }
    }

    @objc private func quit() { NSApp.terminate(nil) }

    @objc private func returnToMac() {
        NSApp.presentationOptions = []
        KeyboardCapture.takeGlobalShortcuts(false)
        views.values.forEach { $0.releaseKeys() }
        NSApp.hide(nil)
    }

    @objc private func returnToDesktop() {
        NSApp.activate()
        guard desktopReady else { preparation?.makeKeyAndOrderFront(nil); return }
        NSApp.presentationOptions = [.autoHideMenuBar, .autoHideDock]
        preparation?.orderOut(nil)
        preferencesVisible = false
        revealReadyOutputs()
        activeOutputs.map { windows[$0] }.first(where: { $0.isVisible })?.makeKeyAndOrderFront(nil)
        NSApp.activate()
        updateCapture()
    }

    private func revealReadyOutputs() {
        guard desktopReady else { return }
        let readyWindows = activeOutputs.compactMap { index -> NSWindow? in
            let window = windows[index]
            guard views[consoles[index].id]?.hasFrame == true,
                  run != nil || views[consoles[index].id]?.accelerated == true,
                  run != nil || link?.readyOutputs.contains("Virtual-\(index + 1)") == true else { return nil }
            return window
        }
        receivedDesktop = !readyWindows.isEmpty
        guard NSApp.isActive, !preferencesVisible else { return }
        let appearing = readyWindows.filter { !$0.isVisible || $0.alphaValue == 0 }
        guard !appearing.isEmpty else { return }
        appearing.forEach { $0.orderFront(nil) }
        if !(NSApp.keyWindow is OutputWindow) { readyWindows.first?.makeKeyAndOrderFront(nil) }
        NSAnimationContext.runAnimationGroup { context in
            context.duration = NSWorkspace.shared.accessibilityDisplayShouldReduceMotion ? 0 : theme?.boot.fade_duration ?? 0
            context.timingFunction = CAMediaTimingFunction(name: .easeOut)
            appearing.forEach { $0.animator().alphaValue = 1 }
        }
    }

    private func placePreparation() {
        let connected = HostScreen.connected
        let selected = configuration?.selectedScreens(available: connected.map(\.id)) ?? []
        guard let screen = connected.first(where: { selected.contains($0.id) })?.screen, let preparation else { return }
        preparation.setFrameOrigin(NSPoint(x: screen.visibleFrame.midX - preparation.frame.width / 2,
                                           y: screen.visibleFrame.midY - preparation.frame.height / 2))
    }

    @objc private func openSettings() {
        guard let configuration, let theme, let preparation else { return }
        placePreparation()
        preferencesVisible = true
        NSApp.presentationOptions = []
        KeyboardCapture.takeGlobalShortcuts(false)
        views.values.forEach { $0.releaseKeys() }
        preparation.settings(configuration, theme: theme, running: machine?.isRunning == true, sharing: sharing) { [weak self] requested in
            guard let self else { return }
            try requested.validate(hostCPUs: ProcessInfo.processInfo.processorCount,
                                   hostMemory: ProcessInfo.processInfo.physicalMemory)
            let directory = try VirtualMachine.personalDirectory()
            try requested.save(to: directory)
            self.configuration = requested
            self.preferencesVisible = false
            if self.machine?.isRunning == true {
                self.place()
                if !self.desktopReady { self.preparation?.contentView = try BootView(theme: theme) }
                self.returnToDesktop()
            }
            else { self.start() }
        }
    }

    private func updateCapture() {
        KeyboardCapture.takeGlobalShortcuts(NSApp.isActive && capture.isAvailable && NSApp.keyWindow is OutputWindow)
    }

    private func screensChanged() {
        if !consoles.isEmpty { place() }
    }

    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        guard let machine, !machineEnded else { return .terminateNow }
        guard !shuttingDown else { return .terminateLater }
        shuttingDown = true
        Task {
            do {
                try await machine.stop()
                sender.reply(toApplicationShouldTerminate: true)
            } catch {
                shuttingDown = false
                KeyboardCapture.takeGlobalShortcuts(false)
                let alert = NSAlert()
                alert.messageText = "Linux ne répond pas"
                alert.informativeText = "Forcer l’arrêt peut perdre les modifications non enregistrées."
                alert.addButton(withTitle: "Continuer à attendre")
                alert.addButton(withTitle: "Forcer l’arrêt")
                if alert.runModal() == .alertSecondButtonReturn {
                    do {
                        try await machine.forceStop()
                        sender.reply(toApplicationShouldTerminate: true)
                    } catch {
                        showError(error)
                        sender.reply(toApplicationShouldTerminate: false)
                    }
                } else { sender.reply(toApplicationShouldTerminate: false) }
            }
        }
        return .terminateLater
    }

    /// One window per Mac screen, as many as the VM has outputs; the outputs left over unplug.
    private func place() {
        let previouslyActive = activeOutputs
        let connected = HostScreen.connected
        let selected = configuration?.selectedScreens(available: connected.map(\.id))
        let chosen = connected.filter { host in
            if let selected { return selected.contains(host.id) }
            return only.isEmpty || only.contains { host.name.localizedCaseInsensitiveContains($0) }
        }
        let hosts = Array(chosen.prefix(consoles.count))
        for host in hosts where screenAssignments[host.id] == nil {
            let occupied = Set(hosts.compactMap { screenAssignments[$0.id] })
            guard let index = consoles.indices.first(where: { !occupied.contains($0) }) else { continue }
            screenAssignments = screenAssignments.filter { $0.value != index }
            screenAssignments[host.id] = index
        }
        let screens = hosts.map(\.screen)
        activeOutputs = hosts.compactMap { screenAssignments[$0.id] }
        let density = run == nil ? max(scale, screens.map(\.backingScaleFactor).max() ?? scale) : scale
        let outputs = Layout.outputs(screens: screens.map(\.frame), scale: density)
        for (index, console) in consoles.enumerated() {
            guard let position = activeOutputs.firstIndex(of: index) else {
                views[console.id]?.resetFrame()
                console.setScreen(width: 0, height: 0, x: 0, y: 0, widthMM: 0, heightMM: 0)
                if index < windows.count {
                    windows[index].orderOut(nil)
                    windows[index].alphaValue = 0
                }
                continue
            }
            let screen = screens[position], output = outputs[position]
            if !previouslyActive.contains(index) { views[console.id]?.resetFrame() }
            let size = millimeters(screen)
            console.setScreen(
                width: output.width, height: output.height, x: output.x, y: output.y,
                widthMM: size.width, heightMM: size.height)
            if index < windows.count {
                windows[index].setFrame(screen.frame, display: true)
            } else { windows.append(window(on: screen, showing: console)) }
        }
        link?.mirror(screens.map(\.frame), refresh: screens.map(\.maximumFramesPerSecond), scale: density, indices: activeOutputs)
        revealReadyOutputs()
    }

    private func window(on screen: NSScreen, showing console: Console) -> NSWindow {
        let window = OutputWindow(
            contentRect: screen.frame, styleMask: [.borderless], backing: .buffered, defer: false)
        window.setFrame(screen.frame, display: false)
        let index = consoles.firstIndex { $0 === console } ?? 0
        let view = views[console.id] ?? OutputView(console: console, index: index, link: link)
        view.onFrame = { [weak self] in self?.revealReadyOutputs() }
        if views[console.id] == nil {
            views[console.id] = view
            do {
                try console.listen(
                    onFrame: { [weak view] frame in view?.show(frame) },
                    onCursor: { [weak view] cursor in view?.pointer(cursor) })
            } catch {
                FileHandle.standardError.write("fuze-launcher: output \(index + 1): \(error)\n".data(using: .utf8)!)
            }
        }
        window.contentView = view
        window.acceptsMouseMovedEvents = true
        window.backgroundColor = .black
        window.alphaValue = 0
        window.collectionBehavior = [.fullScreenNone, .stationary]
        window.makeFirstResponder(view)
        return window
    }

    private func millimeters(_ screen: NSScreen) -> (width: UInt16, height: UInt16) {
        let number = screen.deviceDescription[NSDeviceDescriptionKey("NSScreenNumber")] as? CGDirectDisplayID ?? 0
        let size = CGDisplayScreenSize(number)
        return (UInt16(size.width.rounded()), UInt16(size.height.rounded()))
    }

    func applicationWillTerminate(_ notification: Notification) {
        KeyboardCapture.takeGlobalShortcuts(false)
    }

    func windowWillClose(_ notification: Notification) {
        if desktopReady { returnToDesktop() }
        else { NSApp.terminate(nil) }
    }

    func applicationWillResignActive(_ notification: Notification) {
        KeyboardCapture.takeGlobalShortcuts(false)
        views.values.forEach { $0.releaseKeys() }
    }

    func applicationDidBecomeActive(_ notification: Notification) {
        if desktopReady && !preferencesVisible { returnToDesktop() }
        updateCapture()
    }
}

/// A borderless window still takes the keyboard.
final class OutputWindow: NSWindow {
    override var canBecomeKey: Bool { true }
    override var canBecomeMain: Bool { true }
}

let arguments = CommandLine.arguments.dropFirst()
// `--screen MAG` (repeatable): only the Mac screens whose name holds that, the others stay the Mac's.
let only = zip(arguments, arguments.dropFirst()).filter { $0.0 == "--screen" }.map(\.1)
let run = arguments.enumerated().first { index, argument in
    !argument.hasPrefix("--") && (index == 0 || Array(arguments)[index - 1] != "--screen")
}?.element
let scale: CGFloat = arguments.contains("--retina") ? 2 : 1
MainActor.assumeIsolated {
    let launcher = Launcher(run: run, scale: scale, only: only)
    let app = NSApplication.shared
    app.setActivationPolicy(.regular)
    app.delegate = launcher
    app.run()
}
