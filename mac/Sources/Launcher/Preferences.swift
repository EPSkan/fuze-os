import AppKit
import SwiftUI
import FuzeDisplay

struct HostScreen: Identifiable {
    let screen: NSScreen
    let id: String
    var name: String { screen.localizedName }

    static var connected: [Self] {
        NSScreen.screens.compactMap { screen in
            guard let number = screen.deviceDescription[NSDeviceDescriptionKey("NSScreenNumber")] as? CGDirectDisplayID,
                  let uuid = CGDisplayCreateUUIDFromDisplayID(number)?.takeRetainedValue() else { return nil }
            return Self(screen: screen, id: CFUUIDCreateString(nil, uuid) as String)
        }
    }
}

struct LauncherTheme: Decodable {
    struct Colors: Decodable {
        struct Palette: Decodable { let background: String }
        let dark: Palette
    }
    struct Dimensions: Decodable { let width: CGFloat; let height: CGFloat; let padding: CGFloat; let spacing: CGFloat }
    struct Boot: Decodable {
        let head_height: CGFloat; let spinner_size: CGFloat; let gap: CGFloat
        let frames_per_second: Double; let cycle_duration: Double; let fade_duration: Double
    }
    let launcher: Dimensions
    let boot: Boot
    let color: Colors
    struct Motion: Decodable { let enabled: Bool }
    let animation: Motion

    static func load() throws -> Self {
        guard let resources = Bundle.main.resourceURL else {
            throw VMError.missingResource("theme.json")
        }
        let file = resources.appendingPathComponent("boot/theme.json")
        return try JSONDecoder().decode(Self.self, from: Data(contentsOf: file))
    }
}

struct Preferences: View {
    @State var configuration: VMConfiguration
    @State var screens: [HostScreen]
    let running: Bool
    let theme: LauncherTheme
    var sharing: ServiceSharing
    let save: (VMConfiguration) async throws -> Void
    @State private var failure = ""
    @State private var applying = false

    var body: some View {
        VStack(spacing: theme.launcher.spacing) {
            Form {
                Section("Écrans") {
                    ForEach(screens) { screen in
                        Toggle(screen.name, isOn: Binding(
                            get: { configuration.screens.contains(screen.id) },
                            set: { selected in
                                if selected { configuration.screens.append(screen.id) }
                                else { configuration.screens.removeAll { $0 == screen.id } }
                            })).accessibilityLabel(screen.name)
                    }
                }
                Section("Ressources") {
                    Stepper("Processeur : \(configuration.cpus) cœurs", value: $configuration.cpus,
                            in: 1...max(1, ProcessInfo.processInfo.processorCount - 1))
                    Stepper("Mémoire : \(configuration.memoryMiB / 1024) Gio",
                            value: $configuration.memoryMiB,
                            in: 1024...max(1024, ProcessInfo.processInfo.physicalMemory / (2 * 1024 * 1024)), step: 1024)
                    Text("Mac : \(ProcessInfo.processInfo.processorCount) cœurs, \(ProcessInfo.processInfo.physicalMemory / (1024 * 1024 * 1024)) Gio")
                        .foregroundStyle(.secondary)
                    if running { Text("Les ressources s’appliqueront au prochain démarrage.").foregroundStyle(.secondary) }
                }
                if running {
                    Section("Services Linux sur le Mac") {
                        if sharing.ports.isEmpty { Text("Le partage est automatique.").foregroundStyle(.secondary) }
                        ForEach(sharing.ports, id: \.guest) { port in
                            LabeledContent("Service \(String(port.guest))") {
                                Button("localhost:\(port.host)") {
                                    NSPasteboard.general.clearContents()
                                    NSPasteboard.general.setString("localhost:\(port.host)", forType: .string)
                                }.accessibilityLabel("Copier l’adresse du service \(port.guest)")
                            }
                        }
                        Text("Depuis Linux, le Mac est accessible à l’adresse mac.fuze.").foregroundStyle(.secondary)
                        if !sharing.guestFailure.isEmpty { Text("Un service Linux ne peut pas être partagé : \(sharing.guestFailure)") }
                        if !sharing.failure.isEmpty { Text(sharing.failure) }
                    }
                }
            }.formStyle(.grouped)
            if !failure.isEmpty { Text(failure).foregroundStyle(.primary).accessibilityIdentifier("configuration-error") }
            HStack {
                Button("Quitter") { NSApp.terminate(nil) }.accessibilityLabel("Quitter")
                Spacer()
                Button(running ? "Appliquer" : "Démarrer") {
                    applying = true
                    Task {
                        defer { applying = false }
                        do {
                            try await save(configuration)
                            failure = ""
                        }
                        catch { failure = error.localizedDescription }
                    }
                }.keyboardShortcut(.defaultAction).disabled(applying)
                    .accessibilityLabel(running ? "Appliquer" : "Démarrer")
            }
        }.padding(theme.launcher.padding)
            .onReceive(NotificationCenter.default.publisher(for: NSApplication.didChangeScreenParametersNotification)) { _ in
                screens = HostScreen.connected
            }
    }
}

@MainActor final class PreparationWindow: NSWindow {
    init(theme: LauncherTheme) {
        super.init(contentRect: NSRect(x: 0, y: 0, width: theme.launcher.width, height: theme.launcher.height),
                   styleMask: [.titled, .closable, .miniaturizable], backing: .buffered, defer: false)
        title = "Fuze"
        isReleasedWhenClosed = false
        center()
    }

    func settings(_ configuration: VMConfiguration, theme: LauncherTheme, running: Bool, sharing: ServiceSharing,
                  save: @escaping (VMConfiguration) async throws -> Void) {
        contentView = NSHostingView(rootView: Preferences(configuration: configuration,
            screens: HostScreen.connected, running: running, theme: theme, sharing: sharing, save: save))
        makeKeyAndOrderFront(nil)
        NSApp.activate()
    }
}
