import CoreGraphics
import Testing

@testable import FuzeDisplay

let layout = [
    GuestOutput(name: "Virtual-1", x: 0, y: 0, width: 2560, height: 1440),
    GuestOutput(name: "Virtual-2", x: 2560, y: 0, width: 1600, height: 450),
]

@Test func thePointerLandsOnItsOwnOutput() {
    let middle = Pointer.position(console: 1, at: CGPoint(x: 0.5, y: 0.5), layout: layout)
    #expect(middle == CGPoint(x: 3360.0 / 4160, y: 225.0 / 1440))
    let corner = Pointer.position(console: 0, at: .zero, layout: layout)
    #expect(corner == .zero)
}

@Test func withoutTheGuestLayoutThePointGoesAsIs() {
    let point = CGPoint(x: 0.25, y: 0.75)
    #expect(Pointer.position(console: 0, at: point, layout: []) == point)
    #expect(Pointer.position(console: 5, at: point, layout: layout) == point)
}
