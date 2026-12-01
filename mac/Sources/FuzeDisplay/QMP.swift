import CGio
import Foundation

/// QEMU's control socket: JSON commands, one per line, and file descriptors passed along them.
final class QMP {
    private let socket: UnsafeMutablePointer<GSocket>
    private var buffer = Data()

    init(path: String) throws {
        socket = try checked {
            g_socket_new(G_SOCKET_FAMILY_UNIX, G_SOCKET_TYPE_STREAM, G_SOCKET_PROTOCOL_DEFAULT, $0)
        }
        g_socket_set_timeout(socket, 5)
        let address = g_unix_socket_address_new(path)
        defer { g_object_unref(UnsafeMutableRawPointer(address)) }
        do {
            _ = try checked { g_socket_connect(socket, address, nil, $0) == 0 ? nil : true }
            _ = try reply()  // the greeting
            try execute("qmp_capabilities")
        } catch {
            g_socket_close(socket, nil)
            g_object_unref(UnsafeMutableRawPointer(socket))
            throw error
        }
    }

    deinit {
        g_socket_close(socket, nil)
        g_object_unref(UnsafeMutableRawPointer(socket))
    }

    /// Run a command; QEMU's error comes back as a thrown one.
    @discardableResult
    func execute(_ command: String, _ arguments: [String: Any] = [:], passing fd: Int32? = nil) throws -> Any? {
        var message: [String: Any] = ["execute": command]
        if !arguments.isEmpty { message["arguments"] = arguments }
        var line = try JSONSerialization.data(withJSONObject: message)
        line.append(0x0A)
        try send(line, fd: fd)
        let answer = try reply()
        if let error = answer["error"] as? [String: Any] {
            throw GLibError(description: "\(command): \(error["desc"] ?? error)")
        }
        return answer["return"]
    }

    private func send(_ data: Data, fd: Int32?) throws {
        try data.withUnsafeBytes { bytes in
            var vector = GOutputVector(buffer: bytes.baseAddress, size: gsize(bytes.count))
            var messages: [UnsafeMutablePointer<GSocketControlMessage>?] = []
            if let fd {
                let message = g_unix_fd_message_new()!
                _ = try checked { g_unix_fd_message_append_fd(UnsafeMutableRawPointer(message).assumingMemoryBound(to: GUnixFDMessage.self), fd, $0) == 0 ? nil : true }
                messages.append(UnsafeMutableRawPointer(message).assumingMemoryBound(to: GSocketControlMessage.self))
            }
            defer { messages.forEach { g_object_unref(UnsafeMutableRawPointer($0)) } }
            let sent = try messages.withUnsafeMutableBufferPointer { list in
                try checked { error in
                    let count = g_socket_send_message(
                        socket, nil, &vector, 1, list.baseAddress, Int32(list.count), 0, nil, error)
                    return count < 0 ? nil : count
                }
            }
            guard sent == gssize(bytes.count) else { throw GLibError(description: "QMP: short write") }
        }
    }

    func portForwards() throws -> [PortForward] {
        let table = try execute("human-monitor-command", ["command-line": "info usernet"]) as? String ?? ""
        return Self.portForwards(in: table)
    }

    static func portForwards(in table: String) -> [PortForward] {
        table.split(whereSeparator: \.isNewline).compactMap { line in
            let fields = line.split(whereSeparator: \.isWhitespace)
            guard fields.count == 8, fields[2] == "127.0.0.1",
                  let host = Int(fields[3]), let guest = Int(fields[5]) else { return nil }
            let transport: PortForward.Transport
            switch fields[0] {
            case "TCP[HOST_FORWARD]": transport = .tcp
            case "UDP[HOST_FORWARD]": transport = .udp
            default: return nil
            }
            return PortForward(transport: transport, host: host, guest: guest)
        }
    }

    func updatePorts(from previous: [PortForward], to requested: [PortForward]) throws {
        func change(_ port: PortForward, adding: Bool) throws {
            let command = adding ? "hostfwd_add n0 \(port.rule)" : "hostfwd_remove n0 \(port.endpoint)"
            let answer = try execute("human-monitor-command", ["command-line": command]) as? String ?? ""
            let reply = answer.trimmingCharacters(in: .whitespacesAndNewlines)
            guard adding ? reply.isEmpty : reply.hasSuffix(" removed") else {
                throw VMError.failed("Le port \(port.host) est indisponible sur le Mac.")
            }
        }
        var removed: [PortForward] = [], added: [PortForward] = []
        do {
            for port in previous where !requested.contains(port) {
                try change(port, adding: false)
                removed.append(port)
            }
            for port in requested where !previous.contains(port) {
                try change(port, adding: true)
                added.append(port)
            }
        } catch {
            do {
                for port in added.reversed() { try change(port, adding: false) }
                for port in removed { try change(port, adding: true) }
            } catch {
                throw VMError.failed("Le réseau n’a pas pu être restauré. Redémarre Fuze pour rétablir le partage automatique.")
            }
            throw error
        }
    }

    /// The next answer, skipping the events QEMU sends in between.
    private func reply() throws -> [String: Any] {
        while true {
            let line = try readLine()
            guard let object = try JSONSerialization.jsonObject(with: line) as? [String: Any] else { continue }
            if object["event"] == nil { return object }
        }
    }

    private func readLine() throws -> Data {
        while true {
            if let end = buffer.firstIndex(of: 0x0A) {
                let line = buffer[buffer.startIndex..<end]
                buffer.removeSubrange(buffer.startIndex...end)
                return Data(line)
            }
            var chunk = [UInt8](repeating: 0, count: 4096)
            let count = try checked { g_socket_receive(socket, &chunk, gsize(chunk.count), nil, $0) }
            guard count > 0 else { throw GLibError(description: "QMP: QEMU closed the socket") }
            buffer.append(contentsOf: chunk[0..<Int(count)])
        }
    }
}
