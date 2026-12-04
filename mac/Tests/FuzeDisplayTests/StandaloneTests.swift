import Foundation
import Darwin
import ImageIO
import Testing
import UniformTypeIdentifiers

@testable import FuzeDisplay

private func usage(_ pid: Int32) throws -> rusage_info_v2 {
    var info = rusage_info_v2()
    let result = withUnsafeMutablePointer(to: &info) {
        $0.withMemoryRebound(to: rusage_info_t?.self, capacity: 1) { proc_pid_rusage(pid, RUSAGE_INFO_V2, $0) }
    }
    guard result == 0 else { throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO) }
    return info
}

private func processCPUTime() throws -> Double {
    var info = rusage()
    guard getrusage(RUSAGE_SELF, &info) == 0 else {
        throw POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO)
    }
    return Double(info.ru_utime.tv_sec + info.ru_stime.tv_sec)
        + Double(info.ru_utime.tv_usec + info.ru_stime.tv_usec) / 1_000_000
}

@Test(.enabled(if: ProcessInfo.processInfo.environment["FUZE_TEST_APP"] != nil))
@MainActor func standaloneBootsAndRestartsFromItsBundledImage() async throws {
    let app = URL(fileURLWithPath: try #require(ProcessInfo.processInfo.environment["FUZE_TEST_APP"]))
    let directory = app.deletingLastPathComponent().appendingPathComponent("personal")
    func owner() -> VirtualMachine {
        VirtualMachine(resources: app.appendingPathComponent("Contents/Resources/vm"),
                       executable: app.appendingPathComponent("Contents/MacOS/qemu-system-aarch64"),
                       directory: directory,
                       configuration: VMConfiguration(hostCPUs: 8, hostMemory: 8 * 1024 * 1024 * 1024, primaryScreen: ""))
    }
    var machine = owner()
    try await machine.start()
    do {
        await #expect(throws: VMError.alreadyRunning) { try await machine.start() }
        let second = owner()
        await #expect(throws: VMError.alreadyRunning) { try await second.start() }
        let client = try DisplayClient(qmpPath: directory.appendingPathComponent("qmp.sock").path)
        let consoles = try client.consoles()
        #expect(consoles.count == 8)
        let console = try #require(consoles.first)
        console.setScreen(width: 1280, height: 720, x: 0, y: 0, widthMM: 340, heightMM: 190)
        for extra in consoles.dropFirst() {
            extra.setScreen(width: 0, height: 0, x: 0, y: 0, widthMM: 0, heightMM: 0)
        }
        var lastFrame: Framebuffer?
        var frames = 0
        try console.listen(onFrame: { frame in
            lastFrame = frame
            frames += 1
            if frames <= 75, frames % 15 == 0, let image = frame.image() {
                let file = app.deletingLastPathComponent().appendingPathComponent("boot-\(frames).png")
                if let destination = CGImageDestinationCreateWithURL(file as CFURL, UTType.png.identifier as CFString, 1, nil) {
                    CGImageDestinationAddImage(destination, image, nil)
                    _ = CGImageDestinationFinalize(destination)
                }
            }
        }, onCursor: { _ in })
        let link = try GuestLink(socketPath: directory.appendingPathComponent("link.sock").path)
        link.mirror([CGRect(x: 0, y: 0, width: 1280, height: 720)], refresh: [60], scale: 1)
        let deadline = Date().addingTimeInterval(90)
        while Date() < deadline {
            let serial = (try? String(contentsOf: directory.appendingPathComponent("serial.log"), encoding: .utf8)) ?? ""
            if serial.contains("login:"), lastFrame?.surface != nil, !link.layout.isEmpty, link.ready { break }
            try await Task.sleep(nanoseconds: 500_000_000)
        }
        try #require(lastFrame?.surface != nil)
        let image = try #require(lastFrame?.image())
        let shot = app.deletingLastPathComponent().appendingPathComponent("standalone.png")
        let destination = try #require(CGImageDestinationCreateWithURL(shot as CFURL, UTType.png.identifier as CFString, 1, nil))
        CGImageDestinationAddImage(destination, image, nil)
        #expect(CGImageDestinationFinalize(destination))
        print("Standalone screenshot: \(shot.path)")
        try #require(link.ready, "The shell must have presented a frame before revealing Linux.")
        try #require(!link.layout.isEmpty, "The compositor must answer; a boot splash is not a desktop.")
        let extra = consoles[1]
        var extraFrame: Framebuffer?
        try extra.listen(onFrame: { extraFrame = $0 }, onCursor: { _ in })
        let first = CGRect(x: 0, y: 0, width: 1280, height: 720)
        let secondScreen = CGRect(x: 1280, y: 0, width: 1024, height: 768)
        for _ in 0..<2 {
            extraFrame = nil
            extra.setScreen(width: 1024, height: 768, x: 1280, y: 0, widthMM: 270, heightMM: 200)
            link.mirror([first, secondScreen], refresh: [60, 60], scale: 1)
            let addingDeadline = Date().addingTimeInterval(30)
            while Date() < addingDeadline && (extraFrame?.surface == nil || !link.readyOutputs.contains("Virtual-2")) {
                try await Task.sleep(for: .milliseconds(100))
            }
            try #require(extraFrame?.surface != nil && link.readyOutputs.contains("Virtual-2"),
                         "A newly enabled screen must present its own desktop frame.")
            extra.setScreen(width: 0, height: 0, x: 0, y: 0, widthMM: 0, heightMM: 0)
            link.mirror([first], refresh: [60], scale: 1)
            let removingDeadline = Date().addingTimeInterval(30)
            while Date() < removingDeadline && link.layout.contains(where: { $0.name == "Virtual-2" }) {
                try await Task.sleep(for: .milliseconds(100))
            }
            try #require(!link.layout.contains(where: { $0.name == "Virtual-2" }))
            try #require(!link.readyOutputs.contains("Virtual-2"))
        }
        print("Live displays: two add/remove cycles each wait for a fresh desktop frame")
        let third = consoles[2]
        var thirdFrame: Framebuffer?
        try third.listen(onFrame: { thirdFrame = $0 }, onCursor: { _ in })
        third.setScreen(width: 1024, height: 768, x: 1280, y: 0, widthMM: 270, heightMM: 200)
        link.mirror([first, secondScreen], refresh: [60, 60], scale: 1, indices: [0, 2])
        let gapDeadline = Date().addingTimeInterval(30)
        while Date() < gapDeadline && (thirdFrame?.surface == nil || !link.readyOutputs.contains("Virtual-3")) {
            try await Task.sleep(for: .milliseconds(100))
        }
        try #require(thirdFrame?.surface != nil && link.readyOutputs.contains("Virtual-3"))
        try #require(!link.layout.contains(where: { $0.name == "Virtual-2" }))
        third.setScreen(width: 0, height: 0, x: 0, y: 0, widthMM: 0, heightMM: 0)
        link.mirror([first], refresh: [60], scale: 1)
        let gapRemovalDeadline = Date().addingTimeInterval(30)
        while Date() < gapRemovalDeadline && link.layout.count != 1 {
            try await Task.sleep(for: .milliseconds(100))
        }
        try #require(link.layout.count == 1)
        print("Live displays: nonconsecutive output identities remain stable")
        console.setScreen(width: 2560, height: 1440, x: 0, y: 0, widthMM: 340, heightMM: 190)
        link.mirror([first], refresh: [60], scale: 2)
        let retinaDeadline = Date().addingTimeInterval(30)
        while Date() < retinaDeadline && (lastFrame?.width != 2560 || link.layout.first?.width != 1280) {
            try await Task.sleep(for: .milliseconds(100))
        }
        try #require(lastFrame?.width == 2560 && lastFrame?.height == 1440)
        try #require(link.layout.first?.width == 1280 && link.layout.first?.height == 720)
        console.setScreen(width: 1280, height: 720, x: 0, y: 0, widthMM: 340, heightMM: 190)
        link.mirror([first], refresh: [60], scale: 1)
        let normalDeadline = Date().addingTimeInterval(30)
        while Date() < normalDeadline && lastFrame?.width != 1280 {
            try await Task.sleep(for: .milliseconds(100))
        }
        try #require(lastFrame?.width == 1280)
        print("Retina: native pixels preserve the logical desktop size")
        func reserve(_ transport: PortForward.Transport, port: UInt16 = 0) throws -> (Int32, UInt16) {
            let fd = socket(AF_INET, transport == .tcp ? SOCK_STREAM : SOCK_DGRAM, 0)
            var address = sockaddr_in()
            address.sin_len = UInt8(MemoryLayout<sockaddr_in>.size)
            address.sin_family = sa_family_t(AF_INET)
            address.sin_addr.s_addr = inet_addr("127.0.0.1")
            address.sin_port = port.bigEndian
            let result = withUnsafePointer(to: &address) {
                $0.withMemoryRebound(to: sockaddr.self, capacity: 1) { bind(fd, $0, socklen_t(MemoryLayout<sockaddr_in>.size)) }
            }
            guard result == 0 else { close(fd); throw POSIXError(.EADDRINUSE) }
            var length = socklen_t(MemoryLayout<sockaddr_in>.size)
            withUnsafeMutablePointer(to: &address) {
                $0.withMemoryRebound(to: sockaddr.self, capacity: 1) { _ = getsockname(fd, $0, &length) }
            }
            return (fd, UInt16(bigEndian: address.sin_port))
        }
        let (reserved, port) = try reserve(.tcp)
        close(reserved)
        let forward = PortForward(transport: .tcp, host: Int(port), guest: 80)
        let udp = PortForward(transport: .udp, host: Int(port), guest: 80)
        try await machine.updatePorts([forward, udp])
        #expect(throws: POSIXError.self) { _ = try reserve(.tcp, port: port) }
        #expect(throws: POSIXError.self) { _ = try reserve(.udp, port: port) }
        let (occupied, conflictPort) = try reserve(.tcp)
        defer { close(occupied) }
        let conflict = PortForward(transport: .tcp, host: Int(conflictPort), guest: 80)
        await #expect(throws: VMError.self) { try await machine.updatePorts([conflict]) }
        #expect(throws: POSIXError.self) { _ = try reserve(.tcp, port: port) }
        #expect(throws: POSIXError.self) { _ = try reserve(.udp, port: port) }
        try await machine.updatePorts([])
        let (releasedTCP, _) = try reserve(.tcp, port: port)
        let (releasedUDP, _) = try reserve(.udp, port: port)
        close(releasedTCP)
        close(releasedUDP)
        print("Live TCP/UDP forwarding: add, conflict rollback and removal verified on loopback")
        let pidText = try String(contentsOf: directory.appendingPathComponent("qemu.pid"), encoding: .utf8)
        let pid = try #require(Int32(pidText.trimmingCharacters(in: .whitespacesAndNewlines)))
        do {
            let monitor = try QMP(path: directory.appendingPathComponent("qmp.sock").path)
            let initialStatus = try monitor.execute("query-status") as? [String: Any]
            try #require(initialStatus?["status"] as? String == "running")
            let before = try usage(pid)
            let started = Date()
            try await Task.sleep(nanoseconds: 5_000_000_000)
            let after = try usage(pid)
            let finalStatus = try monitor.execute("query-status") as? [String: Any]
            try #require(finalStatus?["status"] as? String == "running")
            var timebase = mach_timebase_info_data_t()
            mach_timebase_info(&timebase)
            let ticks = after.ri_user_time + after.ri_system_time - before.ri_user_time - before.ri_system_time
            let cpuSeconds = Double(ticks) * Double(timebase.numer) / Double(timebase.denom) / 1_000_000_000
            print(String(format: "Standalone idle: %.2f%% of one core, %.1f MiB physical footprint (4 vCPUs, 4 GiB, 1280x720)",
                         cpuSeconds / Date().timeIntervalSince(started) * 100, Double(after.ri_phys_footprint) / (1024 * 1024)))
        }
        let attributes = try FileManager.default.attributesOfItem(atPath: directory.appendingPathComponent("disk.qcow2").path)
        let inode = try #require(attributes[.systemFileNumber] as? UInt64)
        try await machine.updatePorts([forward])
        // Releasing the owner simulates the launcher exiting without shutting down QEMU.
        machine = owner()
        try await machine.start()
        #expect(machine.portForwards == [forward])
        try await machine.updatePorts([])
        let (afterAdoption, _) = try reserve(.tcp, port: port)
        close(afterAdoption)
        #expect(try String(contentsOf: directory.appendingPathComponent("qemu.pid"), encoding: .utf8) == pidText)
        try await machine.stop()
        #expect(!FileManager.default.fileExists(atPath: directory.appendingPathComponent("qemu.pid").path))
        let stoppedCPU = try processCPUTime()
        try await Task.sleep(nanoseconds: 1_000_000_000)
        #expect(try processCPUTime() - stoppedCPU < 0.5, "Closed display sockets must not spin while the launcher waits.")
        try await machine.start()
        #expect(try FileManager.default.attributesOfItem(atPath: directory.appendingPathComponent("disk.qcow2").path)[.systemFileNumber] as? UInt64 == inode)
        // Shutdown handlers exist only once Linux has booted.
        let restartDeadline = Date().addingTimeInterval(90)
        while Date() < restartDeadline {
            let serial = (try? String(contentsOf: directory.appendingPathComponent("serial.log"), encoding: .utf8)) ?? ""
            if serial.contains("login:") { break }
            try await Task.sleep(nanoseconds: 500_000_000)
        }
        try await machine.stop()
    } catch {
        do { try await machine.stop() }
        catch { try? await machine.forceStop() }
        throw error
    }
}
