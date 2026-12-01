import Darwin
import Foundation

public enum VMError: Error, LocalizedError, Equatable {
    case alreadyRunning
    case missingResource(String)
    case failed(String)
    case startupFailed(String)
    case shutdownTimedOut

    public var errorDescription: String? {
        switch self {
        case .alreadyRunning: return "Fuze est déjà ouvert."
        case .missingResource(let name): return "L’app est incomplète : \(name) manque."
        case .failed(let reason): return reason
        case .startupFailed: return "Fuze n’a pas pu démarrer. Le journal conserve les détails de la panne."
        case .shutdownTimedOut: return "Linux n’a pas terminé son arrêt. Fuze reste ouvert. Réessaie de quitter après avoir fermé ses apps."
        }
    }
}

/// The personal disk outlives the app. Only the app holding its lock controls the VM.
@MainActor public final class VirtualMachine {
    private static let bootTimeout: TimeInterval = 20
    private static let shutdownTimeout: TimeInterval = 30
    private static let pollInterval: UInt64 = 100_000_000
    private static let maximumCPUs = 6
    private static let maximumMemoryMiB: UInt64 = 6144
    private static let minimumMemoryMiB: UInt64 = 1024
    public let directory: URL
    private let resources: URL
    private let executable: URL
    private let cpuCount: Int
    private let memoryMiB: UInt64
    public private(set) var portForwards: [PortForward]
    private var process: Process?
    private var lockFD: Int32 = -1
    private var log: FileHandle?
    private var stopping = false
    private var watch: Task<Void, Never>?
    private var preparation: Task<Void, Error>?
    private var cancelled = false
    public private(set) var isRunning = false
    public var onExit: ((Int32) -> Void)?

    public init(resources: URL, executable: URL, directory: URL, hostCPUs: Int, hostMemory: UInt64,
                configuration: VMConfiguration? = nil) {
        self.resources = resources
        self.executable = executable
        self.directory = directory
        cpuCount = configuration?.cpus ?? max(1, min(Self.maximumCPUs, hostCPUs / 2))
        memoryMiB = configuration?.memoryMiB ?? max(Self.minimumMemoryMiB, min(Self.maximumMemoryMiB, hostMemory / (2 * 1024 * 1024)))
        portForwards = []
    }

    public static func personalDirectory() throws -> URL {
        try FileManager.default.url(for: .applicationSupportDirectory, in: .userDomainMask,
                                    appropriateFor: nil, create: true).appendingPathComponent("Fuze")
    }

    public func start() async throws {
        guard !isRunning, lockFD < 0 else { throw VMError.alreadyRunning }
        cancelled = false
        let files = FileManager.default
        for name in ["Image", "initramfs-linux.img", "base.qcow2", "kernel-cmdline"] {
            guard files.fileExists(atPath: resources.appendingPathComponent(name).path) else {
                throw VMError.missingResource(name)
            }
        }
        guard files.isExecutableFile(atPath: executable.path) else {
            throw VMError.missingResource("QEMU")
        }
        try files.createDirectory(at: directory, withIntermediateDirectories: true,
                                  attributes: [.posixPermissions: 0o700])
        lockFD = open(directory.appendingPathComponent("vm.lock").path, O_CREAT | O_RDWR | O_CLOEXEC, 0o600)
        guard lockFD >= 0 else { throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO) }
        guard flock(lockFD, LOCK_EX | LOCK_NB) == 0 else {
            close(lockFD)
            lockFD = -1
            throw VMError.alreadyRunning
        }
        do {
            // An app crash leaves QEMU alive. Reconnect to our VM rather than touching its disk.
            let pidURL = directory.appendingPathComponent("qemu.pid")
            if let text = try? String(contentsOf: pidURL, encoding: .utf8),
               let pid = Int32(text.trimmingCharacters(in: .whitespacesAndNewlines)), pid > 0, kill(pid, 0) == 0 {
                let monitor = try QMP(path: directory.appendingPathComponent("qmp.sock").path)
                let name = try monitor.execute("query-name") as? [String: String]
                guard name?["name"] == "fuze" else { throw VMError.alreadyRunning }
                portForwards = try monitor.portForwards()
                watch = Task { [weak self] in
                    while !Task.isCancelled && kill(pid, 0) == 0 {
                        try? await Task.sleep(nanoseconds: 1_000_000_000)
                    }
                    guard let self, !self.stopping, !Task.isCancelled else { return }
                    self.isRunning = false
                    self.releaseLock()
                    self.onExit?(0)
                }
                isRunning = true
                return
            }
            let base = resources.appendingPathComponent("base.qcow2")
            let disk = directory.appendingPathComponent("disk.qcow2")
            preparation = Task.detached { try Self.prepareDisk(base: base, disk: disk) }
            try await preparation?.value
            preparation = nil
            guard !cancelled else { throw CancellationError() }
            for name in ["qmp.sock", "link.sock", "qemu.pid"] {
                let file = directory.appendingPathComponent(name)
                if files.fileExists(atPath: file.path) { try files.removeItem(at: file) }
            }
            let logURL = directory.appendingPathComponent("qemu.log")
            files.createFile(atPath: logURL.path, contents: nil, attributes: [.posixPermissions: 0o600])
            log = try FileHandle(forWritingTo: logURL)
            let child = Process()
            child.executableURL = executable
            child.arguments = try arguments()
            child.standardInput = FileHandle.nullDevice
            child.standardOutput = log
            child.standardError = log
            child.terminationHandler = { [weak self] child in
                let status = child.terminationStatus
                let pid = child.processIdentifier
                Task { @MainActor in
                    guard let self, !self.stopping, self.isRunning,
                          self.process?.processIdentifier == pid else { return }
                    self.isRunning = false
                    self.releaseLock()
                    self.onExit?(status)
                }
            }
            try child.run()
            process = child
            isRunning = true
            let deadline = Date().addingTimeInterval(Self.bootTimeout)
            while Date() < deadline {
                guard child.isRunning else { throw VMError.startupFailed(try diagnostics()) }
                if files.fileExists(atPath: directory.appendingPathComponent("qmp.sock").path) {
                    _ = try QMP(path: directory.appendingPathComponent("qmp.sock").path)
                    isRunning = true
                    return
                }
                try await Task.sleep(nanoseconds: Self.pollInterval)
            }
            throw VMError.startupFailed(try diagnostics())
        } catch {
            if let process, process.isRunning {
                process.terminate()
                let deadline = Date().addingTimeInterval(Self.shutdownTimeout)
                while process.isRunning && Date() < deadline {
                    try? await Task.sleep(nanoseconds: Self.pollInterval)
                }
                if process.isRunning {
                    isRunning = true
                    throw error
                }
            }
            process = nil
            isRunning = false
            preparation = nil
            releaseLock()
            throw error
        }
    }

    nonisolated static func prepareDisk(base: URL, disk: URL) throws {
        let files = FileManager.default
        guard !files.fileExists(atPath: disk.path) else { return }
        let temporary = disk.deletingLastPathComponent().appendingPathComponent("disk-\(UUID().uuidString).qcow2")
        defer { try? files.removeItem(at: temporary) }
        // APFS clones retain their blocks when the app is moved or replaced.
        if clonefile(base.path, temporary.path, 0) != 0 {
            try files.copyItem(at: base, to: temporary)
        }
        try files.setAttributes([.posixPermissions: 0o600], ofItemAtPath: temporary.path)
        // Keep the kernel with this disk's modules when the app's factory image changes.
        for name in ["Image", "initramfs-linux.img", "kernel-cmdline"] {
            let data = try Data(contentsOf: base.deletingLastPathComponent().appendingPathComponent(name))
            try data.write(to: disk.deletingLastPathComponent().appendingPathComponent(name), options: .atomic)
        }
        try files.moveItem(at: temporary, to: disk)
    }

    func arguments() throws -> [String] {
        func path(_ name: String) -> String {
            directory.appendingPathComponent(name).path.replacingOccurrences(of: ",", with: ",,")
        }
        let cmdline = try String(contentsOf: directory.appendingPathComponent("kernel-cmdline"), encoding: .utf8)
            .trimmingCharacters(in: .whitespacesAndNewlines)
        return [
            "-name", "fuze", "-machine", "virt,highmem=on,gic-version=3", "-accel", "hvf",
            "-cpu", "host", "-smp", String(cpuCount), "-m", String(memoryMiB), "-vga", "none",
            "-kernel", directory.appendingPathComponent("Image").path,
            "-initrd", directory.appendingPathComponent("initramfs-linux.img").path,
            "-append", "root=LABEL=root rw \(cmdline) console=ttyAMA0 plymouth.ignore-serial-consoles",
            "-drive", "file=\(path("disk.qcow2")),if=virtio,format=qcow2",
            "-device", "virtio-net-pci,netdev=n0,romfile=", "-netdev",
            (["user", "id=n0"] + portForwards.map { "hostfwd=\($0.rule)" }).joined(separator: ","),
            "-device", "virtio-gpu-gl-pci,max_outputs=8,xres=1920,yres=1080",
            "-device", "virtio-keyboard-pci", "-device", "virtio-tablet-pci",
            "-device", "virtio-serial-pci",
            "-chardev", "socket,id=link,path=\(path("link.sock")),server=on,wait=off",
            "-device", "virtserialport,chardev=link,name=be.fuze.display",
            "-audiodev", "coreaudio,id=snd0", "-device", "intel-hda", "-device", "hda-output,audiodev=snd0",
            "-display", "dbus,p2p=yes,gl=on", "-serial", "file:\(directory.appendingPathComponent("serial.log").path)",
            "-qmp", "unix:\(path("qmp.sock")),server,nowait",
            "-pidfile", directory.appendingPathComponent("qemu.pid").path
        ]
    }

    public func stop() async throws {
        if !isRunning, let preparation {
            cancelled = true
            try? await preparation.value
            return
        }
        guard isRunning else { return }
        stopping = true
        defer { stopping = false }
        let socketPath = directory.appendingPathComponent("qmp.sock").path
        try await Task.detached { try QMP(path: socketPath).execute("system_powerdown"); return () }.value
        let deadline = Date().addingTimeInterval(Self.shutdownTimeout)
        while Date() < deadline {
            if process?.isRunning != true && !FileManager.default.fileExists(atPath: directory.appendingPathComponent("qemu.pid").path) {
                watch?.cancel()
                isRunning = false
                process = nil
                releaseLock()
                return
            }
            try await Task.sleep(nanoseconds: Self.pollInterval)
        }
        throw VMError.shutdownTimedOut
    }

    public func diagnostics() throws -> String {
        let text = try String(contentsOf: directory.appendingPathComponent("qemu.log"), encoding: .utf8)
        return String(text.suffix(4096))
    }

    public func updatePorts(_ requested: [PortForward]) async throws {
        guard isRunning else { portForwards = requested; return }
        let previous = portForwards, socketPath = directory.appendingPathComponent("qmp.sock").path
        try await Task.detached {
            try QMP(path: socketPath).updatePorts(from: previous, to: requested)
        }.value
        portForwards = requested
    }

    public func forceStop() async throws {
        guard isRunning else { return }
        stopping = true
        defer { stopping = false }
        if let process, process.isRunning {
            process.terminate()
            let deadline = Date().addingTimeInterval(2)
            while process.isRunning && Date() < deadline { try await Task.sleep(nanoseconds: Self.pollInterval) }
            if process.isRunning { kill(process.processIdentifier, SIGKILL) }
            while process.isRunning { try await Task.sleep(nanoseconds: Self.pollInterval) }
        } else {
            let monitor = try QMP(path: directory.appendingPathComponent("qmp.sock").path)
            let name = try monitor.execute("query-name") as? [String: String]
            guard name?["name"] == "fuze" else { throw VMError.alreadyRunning }
            try monitor.execute("quit")
        }
        watch?.cancel()
        isRunning = false
        process = nil
        releaseLock()
    }

    private func releaseLock() {
        log?.closeFile()
        log = nil
        if lockFD >= 0 {
            close(lockFD)
            lockFD = -1
        }
    }

    deinit {
        watch?.cancel()
        if lockFD >= 0 { close(lockFD) }
    }
}
