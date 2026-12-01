import Foundation
import Observation

@MainActor @Observable public final class ServiceSharing {
    public private(set) var ports: [PortForward] = []
    public var guestFailure = ""
    public private(set) var failure = ""
    @ObservationIgnored public var machine: VirtualMachine? {
        didSet { ports = machine?.portForwards ?? [] }
    }
    @ObservationIgnored private var pending: [Int]?
    @ObservationIgnored private var applying = false

    public init() {}

    public func update(_ services: [Int]) {
        pending = Array(Set(services)).sorted()
        guard !applying else { return }
        applying = true
        Task {
            defer { applying = false }
            while let requested = pending {
                pending = nil
                guard requested != ports.map(\.guest) || !failure.isEmpty else { continue }
                do {
                    let rules = try requested.map { guest in
                        if let previous = ports.first(where: { $0.guest == guest }) { return previous }
                        return PortForward(transport: .tcp, host: try Self.availablePort(preferred: guest), guest: guest)
                    }
                    try await machine?.updatePorts(rules)
                    ports = rules
                    failure = ""
                } catch { failure = "Le partage d’un service a échoué : \(error.localizedDescription)" }
            }
        }
    }

    private static func availablePort(preferred: Int) throws -> Int {
        let fd = socket(AF_INET, SOCK_STREAM, 0)
        guard fd >= 0 else { throw VMError.failed("Impossible de préparer le partage réseau.") }
        defer { close(fd) }
        var address = sockaddr_in()
        address.sin_family = sa_family_t(AF_INET)
        address.sin_len = UInt8(MemoryLayout<sockaddr_in>.size)
        address.sin_addr.s_addr = inet_addr("127.0.0.1")
        func bindPort(_ port: Int) -> Int32 {
            address.sin_port = UInt16(port).bigEndian
            return withUnsafePointer(to: &address) {
                $0.withMemoryRebound(to: sockaddr.self, capacity: 1) { bind(fd, $0, socklen_t(MemoryLayout<sockaddr_in>.size)) }
            }
        }
        if bindPort(preferred) != 0 {
            guard errno == EADDRINUSE, bindPort(0) == 0 else {
                throw VMError.failed("Impossible de trouver une adresse disponible sur le Mac.")
            }
        }
        var length = socklen_t(MemoryLayout<sockaddr_in>.size)
        guard withUnsafeMutablePointer(to: &address, { pointer in
            pointer.withMemoryRebound(to: sockaddr.self, capacity: 1) { getsockname(fd, $0, &length) }
        }) == 0 else { throw VMError.failed("Impossible de lire l’adresse du service.") }
        return Int(UInt16(bigEndian: address.sin_port))
    }
}
