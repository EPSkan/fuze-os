import Foundation
import Testing

@testable import FuzeDisplay

@Test func screenSelectionSurvivesDisconnectionAndUsesOneScreenByDefault() throws {
    var config = VMConfiguration(hostCPUs: 8, hostMemory: 16 * 1024 * 1024 * 1024, primaryScreen: "main")
    #expect(config.selectedScreens(available: ["main", "side"]) == ["main"])
    config.screens = ["side"]
    #expect(config.selectedScreens(available: ["main"]) == ["main"])
    #expect(config.screens == ["side"])
    #expect(config.selectedScreens(available: ["main", "side"]) == ["side"])
    config.screens = []
    #expect(throws: VMError.self) { try config.validate(hostCPUs: 8, hostMemory: 16 * 1024 * 1024 * 1024) }
}

@Test func resourcesArePreconfiguredWithinHostCapacity() throws {
    var config = VMConfiguration(hostCPUs: 8, hostMemory: 16 * 1024 * 1024 * 1024, primaryScreen: "main")
    #expect(config.cpus == 4)
    #expect(config.memoryMiB == 6144)
    try config.validate(hostCPUs: 8, hostMemory: 16 * 1024 * 1024 * 1024)
    config.memoryMiB = 9000
    #expect(throws: VMError.self) { try config.validate(hostCPUs: 8, hostMemory: 16 * 1024 * 1024 * 1024) }
}

@Test func hostPreferencesRoundTripPrivately() throws {
    let directory = FileManager.default.temporaryDirectory.appendingPathComponent("fuze-prefs-\(UUID().uuidString)")
    defer { try? FileManager.default.removeItem(at: directory) }
    #expect(try VMConfiguration.load(from: directory) == nil)
    let config = VMConfiguration(hostCPUs: 4, hostMemory: 8 * 1024 * 1024 * 1024, primaryScreen: "display-uuid")
    try config.save(to: directory)
    #expect(try VMConfiguration.load(from: directory) == config)
    #expect(try FileManager.default.attributesOfItem(atPath: directory.appendingPathComponent("configuration.plist").path)[.posixPermissions] as? Int == 0o600)
}
