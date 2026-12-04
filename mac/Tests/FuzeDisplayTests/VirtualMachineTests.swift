import Darwin
import Foundation
import Testing

@testable import FuzeDisplay

private func fixture() throws -> URL {
    let directory = URL(fileURLWithPath: "/tmp").appendingPathComponent("fuze-test-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: false)
    return directory
}

@Test func personalDiskIsPrivateAndSurvivesAppReplacement() throws {
    let directory = try fixture()
    defer { try? FileManager.default.removeItem(at: directory) }
    let factory = directory.appendingPathComponent("factory")
    let personal = directory.appendingPathComponent("personal")
    try FileManager.default.createDirectory(at: factory, withIntermediateDirectories: false)
    try FileManager.default.createDirectory(at: personal, withIntermediateDirectories: false)
    let base = factory.appendingPathComponent("base.qcow2")
    let disk = personal.appendingPathComponent("disk.qcow2")
    for name in ["Image", "initramfs-linux.img", "kernel-cmdline"] {
        try Data("initial".utf8).write(to: factory.appendingPathComponent(name))
    }
    try Data("base".utf8).write(to: base)
    try FileManager.default.setAttributes([.posixPermissions: 0o444], ofItemAtPath: base.path)
    try VirtualMachine.prepareDisk(base: base, disk: disk)
    #expect(try Data(contentsOf: disk) == Data("base".utf8))
    #expect(try FileManager.default.attributesOfItem(atPath: disk.path)[.posixPermissions] as? Int == 0o600)
    try Data("personal".utf8).write(to: disk)
    try Data("updated".utf8).write(to: factory.appendingPathComponent("Image"))
    #expect(try Data(contentsOf: base) == Data("base".utf8))
    try VirtualMachine.prepareDisk(base: base, disk: disk)
    #expect(try Data(contentsOf: disk) == Data("personal".utf8))
    #expect(try Data(contentsOf: personal.appendingPathComponent("Image")) == Data("initial".utf8))
    #expect(try FileManager.default.contentsOfDirectory(atPath: personal.path).sorted() == ["Image", "disk.qcow2", "initramfs-linux.img", "kernel-cmdline"])
}

@Test @MainActor func standaloneHasNoDeveloperShareOrForwardedSSH() throws {
    let directory = try fixture()
    defer { try? FileManager.default.removeItem(at: directory) }
    let personal = directory.appendingPathComponent("personal, disk")
    try FileManager.default.createDirectory(at: personal, withIntermediateDirectories: false)
    try Data("quiet splash".utf8).write(to: personal.appendingPathComponent("kernel-cmdline"))
    let machine = VirtualMachine(resources: directory, executable: URL(fileURLWithPath: "/usr/bin/false"),
                                 directory: personal,
                                 configuration: VMConfiguration(hostCPUs: 24, hostMemory: 64 * 1024 * 1024 * 1024, primaryScreen: ""))
    let args = try machine.arguments()
    #expect(!args.contains("-virtfs"))
    #expect(!args.contains { $0.contains("hostfwd") })
    #expect(args[try #require(args.firstIndex(of: "-smp")) + 1] == "6")
    #expect(args[try #require(args.firstIndex(of: "-m")) + 1] == "6144")
    #expect(args.contains { $0.contains("personal,, disk/disk.qcow2") })
    #expect(args.contains("virt,highmem=on,gic-version=3"))
}

@Test @MainActor func startupFailureReleasesThePersonalDiskLock() async throws {
    let directory = try fixture()
    defer { try? FileManager.default.removeItem(at: directory) }
    for name in ["Image", "initramfs-linux.img", "base.qcow2", "kernel-cmdline"] {
        try Data("fixture".utf8).write(to: directory.appendingPathComponent(name))
    }
    let personal = directory.appendingPathComponent("personal")
    let machine = VirtualMachine(resources: directory, executable: URL(fileURLWithPath: "/usr/bin/false"),
                                 directory: personal,
                                 configuration: VMConfiguration(hostCPUs: 2, hostMemory: 4 * 1024 * 1024 * 1024, primaryScreen: ""))
    await #expect(throws: VMError.self) { try await machine.start() }
    let descriptor = open(personal.appendingPathComponent("vm.lock").path, O_RDWR)
    defer { close(descriptor) }
    #expect(descriptor >= 0)
    #expect(flock(descriptor, LOCK_EX | LOCK_NB) == 0)
    await #expect(throws: VMError.alreadyRunning) { try await machine.start() }
}
