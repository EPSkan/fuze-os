// swift-tools-version:6.2
import PackageDescription

let package = Package(
    name: "FuzeLauncher",
    platforms: [.macOS(.v26)],
    targets: [
        // GLib's D-Bus: QEMU's display speaks D-Bus, with file descriptors passed along.
        .systemLibrary(
            name: "CGio", path: "Sources/CGio", pkgConfig: "gio-unix-2.0", providers: [.brew(["glib"])]),
        .target(name: "FuzeDisplay", dependencies: ["CGio"]),
        .executableTarget(name: "fuze-launcher", dependencies: ["FuzeDisplay"], path: "Sources/Launcher"),
        .testTarget(name: "FuzeDisplayTests", dependencies: ["FuzeDisplay"]),
    ],
    swiftLanguageModes: [.v5]
)
