import AppKit
import FuzeDisplay

/// Keys the Mac keeps for itself before any app sees them (Cmd+Tab, Cmd+Space, other apps'
/// shortcuts such as Raycast's) go to the guest while the launcher is in front. The tap takes
/// the Accessibility permission; without it, those keys stay with the Mac and the rest still works.
final class KeyboardCapture {
    /// Global shortcuts (the Mac's own and other apps') fire before any event tap: they are
    /// switched off while the launcher is in front, as VM apps do. Private API, no public one exists.
    static func takeGlobalShortcuts(_ take: Bool) {
        _ = CGSSetGlobalHotKeyOperatingMode(CGSMainConnectionID(), take ? 1 : 0)
    }

    private var tap: CFMachPort?
    var isAvailable: Bool { tap != nil }
    private let target: () -> OutputView?

    init(target: @escaping () -> OutputView?) {
        self.target = target
    }

    /// False without the Accessibility permission.
    func start() -> Bool {
        let types: [CGEventType] = [.keyDown, .keyUp, .flagsChanged]
        let mask = types.reduce(CGEventMask(0)) { $0 | (1 << $1.rawValue) }
        tap = CGEvent.tapCreate(
            tap: .cghidEventTap, place: .headInsertEventTap, options: .defaultTap, eventsOfInterest: mask,
            callback: { _, type, event, me in
                Unmanaged<KeyboardCapture>.fromOpaque(me!).takeUnretainedValue().handle(type, event)
            },
            userInfo: Unmanaged.passUnretained(self).toOpaque())
        guard let tap else { return false }
        CFRunLoopAddSource(CFRunLoopGetMain(), CFMachPortCreateRunLoopSource(nil, tap, 0), .commonModes)
        return true
    }

    private func handle(_ type: CGEventType, _ event: CGEvent) -> Unmanaged<CGEvent>? {
        // macOS turns a slow tap off: turn it back on.
        if type == .tapDisabledByTimeout || type == .tapDisabledByUserInput {
            if let tap { CGEvent.tapEnable(tap: tap, enable: true) }
            return Unmanaged.passUnretained(event)
        }
        guard let key = NSEvent(cgEvent: event) else {
            return Unmanaged.passUnretained(event)
        }
        return handle(key) ? nil : Unmanaged.passUnretained(event)
    }

    /// The tap and AppKit use the same escape path, including without Accessibility permission.
    func handle(_ event: NSEvent) -> Bool {
        guard NSApp.isActive else { return false }
        if event.type == .keyDown,
           Keymap.releasesCapture(macKeyCode: event.keyCode, flags: CGEventFlags(rawValue: UInt64(event.modifierFlags.rawValue))) {
            Self.takeGlobalShortcuts(false)
            target()?.releaseKeys()
            NSApp.hide(nil)
            return true
        }
        guard let view = target() else { return false }
        if (event.type == .keyDown || event.type == .keyUp),
           Keymap.keepsHostShortcut(characters: event.charactersIgnoringModifiers,
            flags: CGEventFlags(rawValue: UInt64(event.modifierFlags.rawValue))) {
            return false
        }
        if event.type == .keyDown, event.modifierFlags.contains(.command), event.keyCode == 0x30 {
            Self.takeGlobalShortcuts(false)
            view.releaseKeys()
            NSApp.hide(nil)
            return true
        }
        view.handle(event)
        return true
    }
}

@_silgen_name("CGSMainConnectionID") private func CGSMainConnectionID() -> Int32
@_silgen_name("CGSSetGlobalHotKeyOperatingMode") private func CGSSetGlobalHotKeyOperatingMode(_ connection: Int32, _ mode: Int32) -> Int32
