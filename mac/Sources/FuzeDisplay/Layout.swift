import CoreGraphics

/// Where each guest output sits: Mac screens in Cocoa's space (points, origin bottom left, y up)
/// become outputs placed from the top left (y down), as QEMU and Hyprland count.
public enum Layout {
    public struct Output: Equatable {
        public let x: Int32
        public let y: Int32
        public let width: UInt32
        public let height: UInt32
    }

    /// One output per screen, in the screens' order. `scale` turns points into guest pixels:
    /// 1 renders at the point size, 2 at the Retina pixel size.
    public static func outputs(screens: [CGRect], scale: CGFloat) -> [Output] {
        guard let left = screens.map(\.minX).min(), let top = screens.map(\.maxY).max() else { return [] }
        return screens.map { frame in
            Output(
                x: Int32(((frame.minX - left) * scale).rounded()),
                y: Int32(((top - frame.maxY) * scale).rounded()),
                width: UInt32((frame.width * scale).rounded()),
                height: UInt32((frame.height * scale).rounded()))
        }
    }
}
