import AppKit
import FuzeDisplay

/// One guest output, filling one Mac screen: shows its picture, and sends the keyboard and the
/// mouse to the guest.
final class OutputView: NSView {
    let console: Console
    private(set) var hasFrame = false
    private(set) var accelerated = false
    var onFrame: (() -> Void)?
    private let index: Int
    private let link: GuestLink?
    private var pressed: Set<UInt16> = []
    private var scroll = CGPoint.zero
    private var outputSize = CGSize(width: 1, height: 1)

    /// `index`: which output of the VM this is. `link`: where the guest placed its outputs.
    init(console: Console, index: Int, link: GuestLink?) {
        self.console = console
        self.index = index
        self.link = link
        super.init(frame: .zero)
        wantsLayer = true
        layer?.backgroundColor = .black
        layer?.contentsGravity = .resize
        layer?.magnificationFilter = .linear
    }

    required init?(coder: NSCoder) { fatalError("not used") }

    func show(_ frame: Framebuffer) {
        let wasAccelerated = accelerated
        accelerated = frame.surface != nil
        outputSize = CGSize(width: frame.width, height: frame.height)
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        if let surface = frame.surface {
            // The same surface every frame: say it changed, so Core Animation reads it again.
            // Private selector, the one way to refresh IOSurface contents in place.
            if layer?.contents as AnyObject? !== surface { layer?.contents = surface }
            layer?.perform(NSSelectorFromString("setContentsChanged"))
        } else {
            layer?.contents = frame.image()
        }
        CATransaction.commit()
        if !hasFrame || (!wasAccelerated && accelerated) {
            hasFrame = true
            onFrame?()
        }
    }

    func resetFrame() { hasFrame = false }

    /// Until the guest gives its pointer, it draws it in the picture: no Mac pointer on top.
    private var cursor = OutputView.hidden
    private var guestCursor: NSCursor?

    func pointer(_ event: GuestCursor) {
        switch event {
        case .shape(let image, let hotSpot):
            // The guest draws at `scale` pixels per point; the Mac sizes cursors in points.
            let scale = outputSize.width / max(bounds.width, 1)
            let size = NSSize(width: CGFloat(image.width) / scale, height: CGFloat(image.height) / scale)
            guestCursor = NSCursor(
                image: NSImage(cgImage: image, size: size),
                hotSpot: NSPoint(x: hotSpot.x / scale, y: hotSpot.y / scale))
            cursor = guestCursor!
        case .visible(let visible):
            if let guestCursor { cursor = visible ? guestCursor : Self.hidden }
        }
        window?.invalidateCursorRects(for: self)
        // Over the window now: show it at once, not at the next pointer move.
        if let window, window.isKeyWindow,
            bounds.contains(convert(window.mouseLocationOutsideOfEventStream, from: nil)) {
            cursor.set()
        }
    }

    private static let hidden = NSCursor(image: NSImage(size: NSSize(width: 1, height: 1)), hotSpot: .zero)

    override func resetCursorRects() {
        addCursorRect(bounds, cursor: cursor)
    }

    override var acceptsFirstResponder: Bool { true }
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }

    // MARK: keyboard

    /// Every keyboard event, from the event tap (KeyboardCapture) or the app's own event monitor
    /// when the tap is off: one path, so a key never goes down by one and up by the other.
    func handle(_ event: NSEvent) {
        switch event.type {
        case .keyDown:
            // The guest repeats a held key itself: the Mac's repeats would make extra presses.
            if !event.isARepeat { key(event.keyCode, down: true) }
        case .keyUp:
            key(event.keyCode, down: false)
        case .flagsChanged:
            modifier(event)
        default:
            break
        }
    }

    /// A modifier's state comes from the event's own flags, not from counting changes: a press
    /// made while another app was in front cannot leave it inverted.
    private func modifier(_ event: NSEvent) {
        let code = event.keyCode
        guard let qnum = Keymap.qnum(macKeyCode: code) else { return }
        if code == 0x39 {  // Caps Lock toggles on the Mac: give the guest a whole press.
            console.key(qnum, down: true)
            console.key(qnum, down: false)
            return
        }
        guard let bit = Keymap.deviceBit(macKeyCode: code) else { return }
        key(code, down: event.modifierFlags.rawValue & bit != 0)
    }

    private func key(_ code: UInt16, down: Bool) {
        guard let qnum = Keymap.qnum(macKeyCode: code) else { return }
        if down {
            pressed.insert(code)
        } else if pressed.remove(code) == nil {
            return  // pressed before Fuze was in front: the guest never saw it go down
        }
        console.key(qnum, down: down)
    }

    /// Leaving the window with keys held would leave them stuck in the guest.
    func releaseKeys() {
        for code in pressed {
            if let qnum = Keymap.qnum(macKeyCode: code) { console.key(qnum, down: false) }
        }
        pressed.removeAll()
    }

    // MARK: mouse

    override func mouseMoved(with event: NSEvent) { point(event) }
    override func mouseDragged(with event: NSEvent) { point(event) }
    override func rightMouseDragged(with event: NSEvent) { point(event) }
    override func otherMouseDragged(with event: NSEvent) { point(event) }
    override func mouseDown(with event: NSEvent) { press(.left, event, down: true) }
    override func mouseUp(with event: NSEvent) { press(.left, event, down: false) }
    override func rightMouseDown(with event: NSEvent) { press(.right, event, down: true) }
    override func rightMouseUp(with event: NSEvent) { press(.right, event, down: false) }
    override func otherMouseDown(with event: NSEvent) { press(.middle, event, down: true) }
    override func otherMouseUp(with event: NSEvent) { press(.middle, event, down: false) }

    private func point(_ event: NSEvent) {
        let location = convert(event.locationInWindow, from: nil)
        let local = CGPoint(x: location.x / bounds.width, y: (bounds.height - location.y) / bounds.height)
        let target = Pointer.position(console: index, at: local, layout: link?.layout ?? [])
        console.movePointer(x: Int32(target.x * outputSize.width), y: Int32(target.y * outputSize.height))
    }

    private func press(_ button: MouseButton, _ event: NSEvent, down: Bool) {
        point(event)
        console.button(button, down: down)
    }

    /// The guest scrolls by notches: trackpad deltas add up until they make one.
    override func scrollWheel(with event: NSEvent) {
        let notch: CGFloat = event.hasPreciseScrollingDeltas ? 20 : 1
        scroll.x += event.scrollingDeltaX
        scroll.y += event.scrollingDeltaY
        while abs(scroll.y) >= notch {
            click(scroll.y > 0 ? .wheelUp : .wheelDown)
            scroll.y -= scroll.y > 0 ? notch : -notch
        }
        while abs(scroll.x) >= notch {
            click(scroll.x > 0 ? .wheelLeft : .wheelRight)
            scroll.x -= scroll.x > 0 ? notch : -notch
        }
    }

    private func click(_ button: MouseButton) {
        console.button(button, down: true)
        console.button(button, down: false)
    }
}
