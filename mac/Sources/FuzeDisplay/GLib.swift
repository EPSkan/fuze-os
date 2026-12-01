import CGio
import Foundation

public struct GLibError: Error, CustomStringConvertible {
    public let description: String
}

/// Run a GLib call that reports through a GError, and turn the error into a Swift one.
func checked<T>(_ call: (UnsafeMutablePointer<UnsafeMutablePointer<GError>?>) -> T?) throws -> T {
    var error: UnsafeMutablePointer<GError>?
    let result = call(&error)
    if let error {
        defer { g_error_free(error) }
        throw GLibError(description: String(cString: error.pointee.message))
    }
    guard let result else { throw GLibError(description: "GLib returned nothing") }
    return result
}

/// GDBus flag values (gioenums.h): Swift does not see the C names of these flag enums.
enum DBusFlags {
    static let authenticationClient: UInt32 = 1 << 0
    static let delayMessageProcessing: UInt32 = 1 << 4
}

/// A tuple GVariant from its members, for method arguments (`g_variant_new` is variadic, which
/// Swift cannot call).
func tuple(_ members: [OpaquePointer?]) -> OpaquePointer {
    var members = members
    return g_variant_new_tuple(&members, gsize(members.count))
}

/// Two connected Unix sockets: one end stays here, the other goes to QEMU.
func socketPair() throws -> (Int32, Int32) {
    var fds: [Int32] = [0, 0]
    guard socketpair(AF_UNIX, SOCK_STREAM, 0, &fds) == 0 else {
        throw GLibError(description: "socketpair: \(String(cString: strerror(errno)))")
    }
    return (fds[0], fds[1])
}

/// A GIO stream over one end of a socket pair, as GDBus takes it.
func stream(fd: Int32) throws -> UnsafeMutablePointer<GIOStream> {
    let socket = try checked { g_socket_new_from_fd(fd, $0) }
    let connection = g_socket_connection_factory_create_connection(socket)!
    g_object_unref(UnsafeMutableRawPointer(socket))
    return UnsafeMutableRawPointer(connection).assumingMemoryBound(to: GIOStream.self)
}
