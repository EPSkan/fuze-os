import CGio
import CoreGraphics
import Foundation
import IOSurface

/// The picture of one output, kept whole: QEMU sends it once (Scanout), then changed rectangles
/// (Update). Or QEMU shares its own memory (ScanoutMap) and only says what changed: no copy.
public struct Framebuffer {
    public private(set) var width = 0
    public private(set) var height = 0
    public private(set) var stride = 0
    public private(set) var pixels = Data()
    /// With the GPU: the guest's picture, drawn by the Mac GPU straight into memory both
    /// processes share. Shown as it is.
    public private(set) var surface: IOSurfaceRef?

    mutating func share(_ surface: IOSurfaceRef) {
        self.surface = surface
        width = IOSurfaceGetWidth(surface)
        height = IOSurfaceGetHeight(surface)
        stride = IOSurfaceGetBytesPerRow(surface)
        pixels = Data()
    }

    mutating func replace(width: Int, height: Int, stride: Int, data: UnsafeRawBufferPointer) {
        surface = nil
        self.width = width
        self.height = height
        self.stride = stride
        pixels = Data(data.prefix(stride * height))
    }

    /// Show QEMU's shared memory as it is: `fd` mapped read-only, unmapped with the last picture
    /// that still uses it.
    mutating func map(fd: Int32, offset: Int, width: Int, height: Int, stride: Int) -> Bool {
        let length = offset + stride * height
        let base = mmap(nil, length, PROT_READ, MAP_SHARED, fd, 0)
        guard let base, base != MAP_FAILED else { return false }
        surface = nil
        self.width = width
        self.height = height
        self.stride = stride
        pixels = Data(
            bytesNoCopy: base + offset, count: stride * height,
            deallocator: .custom { _, _ in munmap(base, length) })
        return true
    }

    mutating func update(x: Int, y: Int, width: Int, height: Int, stride: Int, data: UnsafeRawBufferPointer) {
        guard x >= 0, y >= 0, x + width <= self.width, y + height <= self.height else { return }
        pixels.withUnsafeMutableBytes { target in
            for row in 0..<height {
                let from = data.baseAddress! + row * stride
                let to = target.baseAddress! + (y + row) * self.stride + x * 4
                to.copyMemory(from: from, byteCount: width * 4)
            }
        }
    }

    public func image() -> CGImage? {
        let data: Data
        if let surface {
            IOSurfaceLock(surface, .readOnly, nil)
            defer { IOSurfaceUnlock(surface, .readOnly, nil) }
            let base = IOSurfaceGetBaseAddress(surface)
            data = Data(bytes: base, count: stride * height)
        } else {
            data = pixels
        }
        guard width > 0, let provider = CGDataProvider(data: data as CFData) else { return nil }
        return CGImage(
            width: width, height: height, bitsPerComponent: 8, bitsPerPixel: 32, bytesPerRow: stride,
            space: CGColorSpace(name: CGColorSpace.sRGB)!,
            bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.noneSkipFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue),
            provider: provider, decode: nil, shouldInterpolate: false, intent: .defaultIntent)
    }
}

/// The guest's pointer, drawn by the Mac: it moves at once, with no trip through the guest.
public enum GuestCursor {
    /// Its picture, and the point of it that clicks, in the picture's pixels.
    case shape(CGImage, hotSpot: CGPoint)
    case visible(Bool)
}

/// The D-Bus object QEMU calls with the picture of one console, over its own socket.
final class Listener {
    private static let introspection = """
        <node>
          <interface name="org.qemu.Display1.Listener">
            <method name="Scanout">
              <arg type="u" name="width" direction="in"/><arg type="u" name="height" direction="in"/>
              <arg type="u" name="stride" direction="in"/><arg type="u" name="pixman_format" direction="in"/>
              <arg type="ay" name="data" direction="in"/>
            </method>
            <method name="Update">
              <arg type="i" name="x" direction="in"/><arg type="i" name="y" direction="in"/>
              <arg type="i" name="width" direction="in"/><arg type="i" name="height" direction="in"/>
              <arg type="u" name="stride" direction="in"/><arg type="u" name="pixman_format" direction="in"/>
              <arg type="ay" name="data" direction="in"/>
            </method>
            <method name="Disable"/>
            <method name="MouseSet">
              <arg type="i" name="x" direction="in"/><arg type="i" name="y" direction="in"/>
              <arg type="i" name="on" direction="in"/>
            </method>
            <method name="CursorDefine">
              <arg type="i" name="width" direction="in"/><arg type="i" name="height" direction="in"/>
              <arg type="i" name="hot_x" direction="in"/><arg type="i" name="hot_y" direction="in"/>
              <arg type="ay" name="data" direction="in"/>
            </method>
            <property name="Interfaces" type="as" access="read"/>
          </interface>
          <interface name="org.qemu.Display1.Listener.MacOS.IOSurface">
            <method name="ScanoutIOSurface">
              <arg type="u" name="id" direction="in"/>
              <arg type="u" name="width" direction="in"/><arg type="u" name="height" direction="in"/>
            </method>
            <method name="UpdateIOSurface">
              <arg type="i" name="x" direction="in"/><arg type="i" name="y" direction="in"/>
              <arg type="i" name="width" direction="in"/><arg type="i" name="height" direction="in"/>
            </method>
          </interface>
          <interface name="org.qemu.Display1.Listener.Unix.Map">
            <method name="ScanoutMap">
              <arg type="h" name="handle" direction="in"/><arg type="u" name="offset" direction="in"/>
              <arg type="u" name="width" direction="in"/><arg type="u" name="height" direction="in"/>
              <arg type="u" name="stride" direction="in"/><arg type="u" name="pixman_format" direction="in"/>
            </method>
            <method name="UpdateMap">
              <arg type="i" name="x" direction="in"/><arg type="i" name="y" direction="in"/>
              <arg type="i" name="width" direction="in"/><arg type="i" name="height" direction="in"/>
            </method>
          </interface>
        </node>
        """

    private var connection: OpaquePointer?
    private var framebuffer = Framebuffer()
    private let onFrame: (Framebuffer) -> Void
    private let onCursor: (GuestCursor) -> Void
    private var frameQueued = false
    private var lastCursor = Data()
    private let lock = NSLock()

    init(fd: Int32, onFrame: @escaping (Framebuffer) -> Void, onCursor: @escaping (GuestCursor) -> Void) throws {
        self.onFrame = onFrame
        self.onCursor = onCursor
        let io = try stream(fd: fd)
        defer { g_object_unref(UnsafeMutableRawPointer(io)) }
        // QEMU answers RegisterListener only once this connection has authenticated, as the
        // server: authenticate as the client, without waiting here (the call is not even sent
        // yet). Its calls wait until the object below exists.
        let flags = GDBusConnectionFlags(
            rawValue: DBusFlags.authenticationClient | DBusFlags.delayMessageProcessing)
        let me = Unmanaged.passRetained(self).toOpaque()
        g_dbus_connection_new(io, nil, flags, nil, nil, { _, result, me in
            let listener = Unmanaged<Listener>.fromOpaque(me!).takeRetainedValue()
            listener.connected(result!)
        }, me)
    }

    private func connected(_ result: OpaquePointer) {
        guard let connection = try? checked({ g_dbus_connection_new_finish(result, $0) }) else { return }
        self.connection = connection
        let node = try! checked { g_dbus_node_info_new_for_xml(Self.introspection, $0) }
        var vtable = GDBusInterfaceVTable(
            method_call: { _, _, _, _, method, parameters, invocation, me in
                let listener = Unmanaged<Listener>.fromOpaque(me!).takeUnretainedValue()
                listener.handle(String(cString: method!), parameters!, invocation!)
                g_dbus_method_invocation_return_value(invocation, nil)
            },
            get_property: { _, _, _, _, _, _, _ in
                // Tells QEMU it may share its memory, or the GPU's, instead of sending pictures.
                let names = ["org.qemu.Display1.Listener.MacOS.IOSurface", "org.qemu.Display1.Listener.Unix.Map"]
                var shared: [UnsafePointer<gchar>?] = names.map { UnsafePointer(strdup($0)) } + [nil]
                defer { shared.forEach { free(UnsafeMutablePointer(mutating: $0)) } }
                return g_variant_ref_sink(g_variant_new_strv(&shared, gssize(names.count)))
            },
            set_property: nil, padding: (nil, nil, nil, nil, nil, nil, nil, nil))
        for index in 0..<3 {
            _ = try? checked {
                g_dbus_connection_register_object(
                    connection, "/org/qemu/Display1/Listener", node.pointee.interfaces[index], &vtable,
                    Unmanaged.passRetained(self).toOpaque(), nil, $0)
            }
        }
        g_dbus_connection_start_message_processing(connection)
    }

    private func handle(_ method: String, _ parameters: OpaquePointer, _ invocation: OpaquePointer) {
        func int(_ index: Int) -> Int {
            let child = g_variant_get_child_value(parameters, gsize(index))!
            defer { g_variant_unref(child) }
            switch String(cString: g_variant_get_type_string(child)) {
            case "i": return Int(g_variant_get_int32(child))
            case "h": return Int(g_variant_get_handle(child))
            default: return Int(g_variant_get_uint32(child))
            }
        }
        func bytes(_ index: Int, _ body: (UnsafeRawBufferPointer) -> Void) {
            let child = g_variant_get_child_value(parameters, gsize(index))!
            defer { g_variant_unref(child) }
            var count: gsize = 0
            let raw = g_variant_get_fixed_array(child, &count, 1)
            body(UnsafeRawBufferPointer(start: raw, count: Int(count)))
        }
        switch method {
        case "CursorDefine":
            var image: CGImage?
            bytes(4) { data in
                // The guest sends its pointer again with every move: only a new picture counts.
                let picture = Data(data) + withUnsafeBytes(of: (int(2), int(3))) { Data($0) }
                guard picture != lastCursor else { return }
                lastCursor = picture
                let (width, height) = (int(0), int(1))
                guard width > 0, height > 0, data.count >= width * height * 4,
                    let provider = CGDataProvider(data: Data(data.prefix(width * height * 4)) as CFData)
                else { return }
                image = CGImage(
                    width: width, height: height, bitsPerComponent: 8, bitsPerPixel: 32, bytesPerRow: width * 4,
                    space: CGColorSpace(name: CGColorSpace.sRGB)!,
                    bitmapInfo: CGBitmapInfo(
                        rawValue: CGImageAlphaInfo.premultipliedFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue),
                    provider: provider, decode: nil, shouldInterpolate: true, intent: .defaultIntent)
            }
            if let image {
                let hotSpot = CGPoint(x: int(2), y: int(3))
                DispatchQueue.main.async { [self] in onCursor(.shape(image, hotSpot: hotSpot)) }
            }
            return
        case "MouseSet":
            let visible = int(2) != 0
            DispatchQueue.main.async { [self] in onCursor(.visible(visible)) }
            return
        default:
            break
        }
        lock.lock()
        switch method {
        case "Scanout":
            bytes(4) { framebuffer.replace(width: int(0), height: int(1), stride: int(2), data: $0) }
        case "ScanoutMap":
            let message = g_dbus_method_invocation_get_message(invocation)
            guard let fds = g_dbus_message_get_unix_fd_list(message),
                let fd = try? checked({ g_unix_fd_list_get(fds, Int32(int(0)), $0) })
            else {
                lock.unlock()
                return
            }
            defer { close(fd) }
            guard framebuffer.map(fd: fd, offset: int(1), width: int(2), height: int(3), stride: int(4)) else {
                lock.unlock()
                return
            }
        case "UpdateMap", "UpdateIOSurface":
            break
        case "ScanoutIOSurface":
            guard let surface = IOSurfaceLookup(IOSurfaceID(int(0))) else {
                lock.unlock()
                return
            }
            framebuffer.share(surface)
        case "Update":
            bytes(6) {
                framebuffer.update(x: int(0), y: int(1), width: int(2), height: int(3), stride: int(4), data: $0)
            }
        default:
            lock.unlock()
            return
        }
        // Many updates come per frame: show the picture once the main thread is free.
        let schedule = !frameQueued
        frameQueued = true
        lock.unlock()
        if schedule {
            DispatchQueue.main.async { [self] in
                lock.lock()
                let frame = framebuffer
                frameQueued = false
                lock.unlock()
                onFrame(frame)
            }
        }
    }
}
