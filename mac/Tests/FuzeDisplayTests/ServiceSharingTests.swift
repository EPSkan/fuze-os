import Foundation
import Testing
@testable import FuzeDisplay

@Test @MainActor func automaticSharingKeepsPortsAndResolvesHostConflicts() async throws {
    let socketFD = socket(AF_INET, SOCK_STREAM, 0)
    #expect(socketFD >= 0)
    defer { close(socketFD) }
    var address = sockaddr_in()
    address.sin_family = sa_family_t(AF_INET)
    address.sin_len = UInt8(MemoryLayout<sockaddr_in>.size)
    address.sin_addr.s_addr = inet_addr("127.0.0.1")
    #expect(withUnsafePointer(to: &address) {
        $0.withMemoryRebound(to: sockaddr.self, capacity: 1) { bind(socketFD, $0, socklen_t(MemoryLayout<sockaddr_in>.size)) }
    } == 0)
    var length = socklen_t(MemoryLayout<sockaddr_in>.size)
    #expect(withUnsafeMutablePointer(to: &address) {
        $0.withMemoryRebound(to: sockaddr.self, capacity: 1) { getsockname(socketFD, $0, &length) }
    } == 0)
    let occupied = Int(UInt16(bigEndian: address.sin_port))
    let sharing = ServiceSharing()
    sharing.update([occupied, occupied])
    try await Task.sleep(for: .milliseconds(100))
    #expect(sharing.ports.count == 1)
    #expect(sharing.ports[0].host != occupied)
    #expect(sharing.ports[0].guest == occupied)
    let assigned = sharing.ports
    sharing.update([occupied])
    try await Task.sleep(for: .milliseconds(100))
    #expect(sharing.ports == assigned)
    sharing.update([])
    try await Task.sleep(for: .milliseconds(100))
    #expect(sharing.ports.isEmpty)
}

@Test func recoveringNetworkRulesIgnoresEstablishedConnections() {
    let table = """
    Hub -1 (n0):
      Protocol[State] FD Source Address Port Dest. Address Port RecvQ SendQ
      TCP[HOST_FORWARD] 4 127.0.0.1 3000 10.0.2.15 3000 0 0
      UDP[HOST_FORWARD] 5 127.0.0.1 8080 10.0.2.15 8081 0 0
      TCP[ESTABLISHED] 6 127.0.0.1 3000 10.0.2.15 49000 0 0
    """
    #expect(QMP.portForwards(in: table.replacingOccurrences(of: "\n", with: "\r\n")) == [PortForward(transport: .tcp, host: 3000, guest: 3000),
                                          PortForward(transport: .udp, host: 8080, guest: 8081)])
}
