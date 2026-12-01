import CoreGraphics
import Testing

@testable import FuzeDisplay

@Test func screensBecomeOutputsFromTheTopLeft() {
    // A laptop, and a bigger screen above it and to the right (Cocoa: y goes up).
    let laptop = CGRect(x: 0, y: 0, width: 1512, height: 982)
    let above = CGRect(x: 500, y: 982, width: 2560, height: 1440)
    #expect(
        Layout.outputs(screens: [laptop, above], scale: 1) == [
            .init(x: 0, y: 1440, width: 1512, height: 982),
            .init(x: 500, y: 0, width: 2560, height: 1440),
        ])
    #expect(Layout.outputs(screens: [laptop], scale: 2) == [.init(x: 0, y: 0, width: 3024, height: 1964)])
    #expect(Layout.outputs(screens: [], scale: 1).isEmpty)
}
