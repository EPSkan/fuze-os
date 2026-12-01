import CGio
import Foundation

/// QEMU's D-Bus display (`-display dbus,p2p=yes`), reached through its control socket: one
/// console per output of the virtual GPU, each with its picture, keyboard and mouse.
public final class DisplayClient {
    let connection: OpaquePointer

    /// Connect to the QEMU whose control socket is at `qmpPath`.
    public init(qmpPath: String) throws {
        // QEMU's control socket takes one client at a time: hold it only to hand over the display
        // socket, then leave it to tools (tools/vm stop, key, click).
        let qmp = try QMP(path: qmpPath)
        let (ours, theirs) = try socketPair()
        try qmp.execute("getfd", ["fdname": "fuze-display"], passing: theirs)
        close(theirs)
        try qmp.execute("add_client", ["protocol": "@dbus-display", "fdname": "fuze-display"])
        let io = try stream(fd: ours)
        connection = try checked {
            g_dbus_connection_new_sync(
                io, nil, GDBusConnectionFlags(rawValue: DBusFlags.authenticationClient), nil, nil, $0)
        }
        g_object_unref(UnsafeMutableRawPointer(io))
        Self.startMainLoop()
    }

    /// The console of every output, in order: console N shows output N.
    public func consoles() throws -> [Console] {
        let ids = try property(path: "/org/qemu/Display1/VM", interface: "org.qemu.Display1.VM", name: "ConsoleIDs")
        defer { g_variant_unref(ids) }
        var count: gsize = 0
        let raw = g_variant_get_fixed_array(ids, &count, gsize(MemoryLayout<UInt32>.size))!
        let list = UnsafeBufferPointer(start: raw.assumingMemoryBound(to: UInt32.self), count: Int(count))
        return try list.compactMap { id in
            let console = Console(client: self, id: id)
            return try console.isGraphic() ? console : nil
        }
    }

    func property(path: String, interface: String, name: String) throws -> OpaquePointer {
        let reply = try call(
            path: path, interface: "org.freedesktop.DBus.Properties", method: "Get",
            arguments: [g_variant_new_string(interface), g_variant_new_string(name)])
        defer { g_variant_unref(reply) }
        let boxed = g_variant_get_child_value(reply, 0)!
        defer { g_variant_unref(boxed) }
        return g_variant_get_variant(boxed)
    }

    @discardableResult
    func call(
        path: String, interface: String, method: String, arguments: [OpaquePointer?],
        fds: UnsafeMutablePointer<GUnixFDList>? = nil
    ) throws -> OpaquePointer {
        try checked {
            g_dbus_connection_call_with_unix_fd_list_sync(
                connection, nil, path, interface, method, tuple(arguments), nil,
                GDBusCallFlags(rawValue: 0), -1, fds, nil, nil, $0)
        }
    }

    /// Input goes out without waiting for an answer: a slow reply must not hold the next key.
    func send(path: String, interface: String, method: String, arguments: [OpaquePointer?]) {
        g_dbus_connection_call(
            connection, nil, path, interface, method, tuple(arguments), nil,
            GDBusCallFlags(rawValue: 0), -1, nil, nil, nil)
    }

    /// GDBus delivers incoming calls (the pictures) on GLib's main context: one thread runs it.
    private static let mainLoop: Void = {
        let thread = Thread {
            let loop = g_main_loop_new(nil, 0)
            g_main_loop_run(loop)
        }
        thread.name = "glib"
        thread.start()
    }()

    private static func startMainLoop() { _ = mainLoop }
}

public final class Console {
    unowned let client: DisplayClient
    public let id: UInt32
    var path: String { "/org/qemu/Display1/Console_\(id)" }
    private var listener: Listener?

    init(client: DisplayClient, id: UInt32) {
        self.client = client
        self.id = id
    }

    func isGraphic() throws -> Bool {
        let type = try client.property(path: path, interface: "org.qemu.Display1.Console", name: "Type")
        defer { g_variant_unref(type) }
        return String(cString: g_variant_get_string(type, nil)) == "Graphic"
    }

    /// Receive the picture and the pointer: both run on the main thread after every change.
    public func listen(
        onFrame: @escaping (Framebuffer) -> Void, onCursor: @escaping (GuestCursor) -> Void
    ) throws {
        let (ours, theirs) = try socketPair()
        let listener = try Listener(fd: ours, onFrame: onFrame, onCursor: onCursor)
        self.listener = listener
        let fds = g_unix_fd_list_new()!
        defer { g_object_unref(UnsafeMutableRawPointer(fds)) }
        let index = try checked { g_unix_fd_list_append(fds, theirs, $0) }
        close(theirs)
        try client.call(
            path: path, interface: "org.qemu.Display1.Console", method: "RegisterListener",
            arguments: [g_variant_new_handle(index)], fds: fds)
    }

    /// Tell the guest the size of the window that shows this output: a size of zero unplugs the
    /// output, any other plugs it in at that size. `x` and `y` place it among the other outputs.
    public func setScreen(width: UInt32, height: UInt32, x: Int32, y: Int32, widthMM: UInt16, heightMM: UInt16) {
        client.send(
            path: path, interface: "org.qemu.Display1.Console", method: "SetUIInfo",
            arguments: [
                g_variant_new_uint16(widthMM), g_variant_new_uint16(heightMM),
                g_variant_new_int32(x), g_variant_new_int32(y),
                g_variant_new_uint32(width), g_variant_new_uint32(height),
            ])
    }

    /// A key, by its QEMU number (PC scan code, 0x80 added for the extended ones).
    public func key(_ qnum: UInt32, down: Bool) {
        client.send(
            path: path, interface: "org.qemu.Display1.Keyboard", method: down ? "Press" : "Release",
            arguments: [g_variant_new_uint32(qnum)])
    }

    /// The pointer, in pixels of this output.
    public func movePointer(x: Int32, y: Int32) {
        client.send(
            path: path, interface: "org.qemu.Display1.Mouse", method: "SetAbsPosition",
            arguments: [g_variant_new_uint32(UInt32(max(x, 0))), g_variant_new_uint32(UInt32(max(y, 0)))])
    }

    public func button(_ button: MouseButton, down: Bool) {
        client.send(
            path: path, interface: "org.qemu.Display1.Mouse", method: down ? "Press" : "Release",
            arguments: [g_variant_new_uint32(button.rawValue)])
    }
}

/// QEMU's numbering of mouse buttons; the wheel is buttons too, pressed once per notch.
public enum MouseButton: UInt32 {
    case left = 0, middle, right, wheelUp, wheelDown, side, extra, wheelLeft, wheelRight
}
