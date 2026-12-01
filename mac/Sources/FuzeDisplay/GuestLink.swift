import CoreGraphics
import Foundation

/// One guest output, where the guest placed it, in its logical pixels.
public struct GuestOutput: Decodable, Equatable {
    public let name: String
    public let x: Double
    public let y: Double
    public let width: Double
    public let height: Double
}

/// The guest's own layout, which only it knows (its Displays settings arrange the outputs). It
/// comes over a serial port, one JSON line per change, from `fuze displays link`.
public final class GuestLink {
    public private(set) var layout: [GuestOutput] = []
    public private(set) var ready = false
    public private(set) var readyOutputs: Set<String> = []
    public var onSharingError: ((String) -> Void)?
    public var onServicesChanged: (([Int]) -> Void)?
    public var onReady: ((Bool) -> Void)?
    public var onOutputsChanged: (() -> Void)?
    private let handle: FileHandle
    private var buffer = Data()

    public init(socketPath: String) throws {
        let fd = socket(AF_UNIX, SOCK_STREAM, 0)
        var address = sockaddr_un()
        address.sun_family = sa_family_t(AF_UNIX)
        withUnsafeMutableBytes(of: &address.sun_path) { path in
            path.copyBytes(from: socketPath.utf8.prefix(path.count - 1))
        }
        let connected = withUnsafePointer(to: &address) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                connect(fd, $0, socklen_t(MemoryLayout<sockaddr_un>.size))
            }
        }
        guard connected == 0 else {
            close(fd)
            throw GLibError(description: "\(socketPath): \(String(cString: strerror(errno)))")
        }
        handle = FileHandle(fileDescriptor: fd, closeOnDealloc: true)
        handle.readabilityHandler = { [weak self] handle in
            let data = handle.availableData
            guard !data.isEmpty else { handle.readabilityHandler = nil; return }
            DispatchQueue.main.async { self?.receive(data) }
        }
    }

    /// Keep console identities when a screen in the middle disconnects: `indices` names each
    /// frame's console. Positions follow the Mac's points, sizes its pixels and refresh rates.
    public func mirror(_ frames: [CGRect], refresh: [Int], scale: CGFloat, indices: [Int]? = nil) {
        let indices = indices ?? Array(frames.indices)
        let points = Layout.outputs(screens: frames, scale: 1)
        let pixels = Layout.outputs(screens: frames, scale: scale)
        readyOutputs.formIntersection(Set(indices.map { "Virtual-\($0 + 1)" }))
        let places = points.indices.map { index in
            [
                "name": "Virtual-\(indices[index] + 1)", "x": Int(points[index].x), "y": Int(points[index].y),
                "width": Int(pixels[index].width), "height": Int(pixels[index].height),
                "refresh": refresh[index],
            ] as [String: Any]
        }
        guard var line = try? JSONSerialization.data(withJSONObject: ["scale": scale, "arrange": places])
        else { return }
        line.append(0x0A)
        try? handle.write(contentsOf: line)
    }

    private func receive(_ data: Data) {
        buffer.append(data)
        while let end = buffer.firstIndex(of: 0x0A) {
            let line = buffer[buffer.startIndex..<end]
            buffer.removeSubrange(buffer.startIndex...end)
            if let layout = try? JSONDecoder().decode([GuestOutput].self, from: line) {
                self.layout = layout
            } else if let packet = try? JSONSerialization.jsonObject(with: line) as? [String: Any],
                      let services = packet["services"] as? [Int] {
                onSharingError?(packet["sharingError"] as? String ?? "")
                onServicesChanged?(services.filter { (1024...65535).contains($0) })
            } else if let packet = try? JSONSerialization.jsonObject(with: line) as? [String: Any],
                      let ready = packet["ready"] as? Bool {
                let outputs = Set(packet["outputs"] as? [String] ?? [])
                let changed = readyOutputs != outputs
                readyOutputs = outputs
                if self.ready != ready {
                    self.ready = ready
                    onReady?(ready)
                }
                if changed { onOutputsChanged?() }
            }
        }
    }
}

public enum Pointer {
    /// What to send on console `index` (output "Virtual-<index + 1>") for a point at `local`, a
    /// fraction of that output: QEMU spreads each console's positions over the guest's whole
    /// layout, so the fraction must be of the layout, aimed at that output's place in it.
    public static func position(console index: Int, at local: CGPoint, layout: [GuestOutput]) -> CGPoint {
        guard let output = layout.first(where: { $0.name == "Virtual-\(index + 1)" }),
            let left = layout.map(\.x).min(), let top = layout.map(\.y).min(),
            let right = layout.map({ $0.x + $0.width }).max(), let bottom = layout.map({ $0.y + $0.height }).max(),
            right > left, bottom > top
        else { return local }
        return CGPoint(
            x: (output.x + local.x * output.width - left) / (right - left),
            y: (output.y + local.y * output.height - top) / (bottom - top))
    }
}
