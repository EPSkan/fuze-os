import Testing
import CoreGraphics

@testable import FuzeDisplay

@Test func hostEscapeWorksWithEitherSideAndIgnoresUnrelatedKeys() {
    #expect(Keymap.releasesCapture(macKeyCode: 0x35, flags: [.maskControl, .maskAlternate]))
    #expect(Keymap.releasesCapture(macKeyCode: 0x35, flags: [.maskControl, .maskAlternate, .maskShift]))
    #expect(!Keymap.releasesCapture(macKeyCode: 0x35, flags: [.maskControl]))
    #expect(!Keymap.releasesCapture(macKeyCode: 0x35, flags: [.maskAlternate]))
    #expect(!Keymap.releasesCapture(macKeyCode: 0x00, flags: [.maskControl, .maskAlternate]))
}

@Test func keysKeepTheirPlace() {
    #expect(Keymap.qnum(macKeyCode: 0x0C) == 0x10)  // Q on QWERTY, A on AZERTY: the same key
    #expect(Keymap.qnum(macKeyCode: 0x37) == 0xDB)  // Cmd is Super
    #expect(Keymap.qnum(macKeyCode: 0x7E) == 0xC8)  // up arrow, an extended key
    #expect(Keymap.qnum(macKeyCode: 0x69) == 0xB7)  // F13, a PC keyboard's Print Screen
    #expect(Keymap.qnum(macKeyCode: 0xFF) == nil)
}

@Test func hostCommandsUseLettersRatherThanQWERTYPositions() {
    for characters in ["q", "Q", "m", ","] {
        #expect(Keymap.keepsHostShortcut(characters: characters, flags: .maskCommand))
        #expect(!Keymap.keepsHostShortcut(characters: characters, flags: .maskControl))
    }
    #expect(!Keymap.keepsHostShortcut(characters: "a", flags: .maskCommand))
    #expect(!Keymap.keepsHostShortcut(characters: nil, flags: .maskCommand))
}

@Test func noTwoMacKeysPressTheSameGuestKey() {
    #expect(Set(Keymap.table.values).count == Keymap.table.count)
}

@Test func everyModifierIsMapped() {
    #expect(Keymap.modifiers.allSatisfy { Keymap.qnum(macKeyCode: $0) != nil })
}

@Test func everyHeldModifierHasItsFlag() {
    let held = Keymap.modifiers.subtracting([0x39])  // Caps Lock toggles, it is never held
    #expect(held.allSatisfy { Keymap.deviceBit(macKeyCode: $0) != nil })
    #expect(Set(Keymap.deviceBits.values).count == Keymap.deviceBits.count)
}
