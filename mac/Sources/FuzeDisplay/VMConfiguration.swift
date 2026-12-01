import Foundation

public struct PortForward: Codable, Equatable, Hashable, Sendable {
    public enum Transport: String, Codable, Sendable { case tcp, udp }
    public var transport: Transport
    public var host: Int
    public var guest: Int

    public init(transport: Transport, host: Int, guest: Int) {
        self.transport = transport
        self.host = host
        self.guest = guest
    }

    var rule: String { "\(transport.rawValue):127.0.0.1:\(host)-:\(guest)" }
    var endpoint: String { "\(transport.rawValue):127.0.0.1:\(host)" }
}

public struct VMConfiguration: Codable, Equatable, Sendable {
    public var cpus: Int
    public var memoryMiB: UInt64
    public var screens: [String]

    public init(hostCPUs: Int, hostMemory: UInt64, primaryScreen: String) {
        cpus = max(1, min(6, hostCPUs / 2))
        memoryMiB = max(1024, min(6144, hostMemory / (2 * 1024 * 1024)))
        screens = [primaryScreen]
    }

    public func validate(hostCPUs: Int, hostMemory: UInt64) throws {
        guard (1...max(1, hostCPUs - 1)).contains(cpus),
              memoryMiB >= 1024, memoryMiB <= max(1024, hostMemory / (2 * 1024 * 1024)) else {
            throw VMError.failed("Les ressources demandées dépassent celles disponibles sur ce Mac.")
        }
        guard !screens.isEmpty, screens.count <= 8, Set(screens).count == screens.count else {
            throw VMError.failed("Choisis entre un et huit écrans différents.")
        }

    }

    public func selectedScreens(available: [String]) -> [String] {
        let connected = screens.filter { available.contains($0) }
        return connected.isEmpty ? Array(available.prefix(1)) : connected
    }

    public static func load(from directory: URL) throws -> Self? {
        let file = directory.appendingPathComponent("configuration.plist")
        guard FileManager.default.fileExists(atPath: file.path) else { return nil }
        return try PropertyListDecoder().decode(Self.self, from: Data(contentsOf: file))
    }

    public func save(to directory: URL) throws {
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true,
                                                attributes: [.posixPermissions: 0o700])
        let file = directory.appendingPathComponent("configuration.plist")
        try PropertyListEncoder().encode(self).write(to: file, options: .atomic)
        try FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: file.path)
    }
}
