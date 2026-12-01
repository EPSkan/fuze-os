import AppKit
import FuzeDisplay

final class BootView: NSView {
    private let head = CALayer()
    private let spinner = CALayer()
    private let theme: LauncherTheme

    init(theme: LauncherTheme) throws {
        self.theme = theme
        super.init(frame: .zero)
        wantsLayer = true
        guard let resources = Bundle.main.resourceURL else { throw VMError.missingResource("Resources") }
        let directory = resources.appendingPathComponent("boot")
        func picture(_ name: String) throws -> CGImage {
            guard let source = CGImageSourceCreateWithURL(directory.appendingPathComponent(name) as CFURL, nil),
                  let image = CGImageSourceCreateImageAtIndex(source, 0, nil) else { throw VMError.missingResource(name) }
            return image
        }
        head.contents = try picture("head.png")
        head.contentsGravity = .resizeAspect
        layer?.backgroundColor = theme.color.dark.background.cgColor
        layer?.addSublayer(head)
        layer?.addSublayer(spinner)
        let count = Int(theme.boot.cycle_duration * theme.boot.frames_per_second)
        let frames = try (0..<count).map { try picture(String(format: "spinner-%03d.png", $0)) }
        spinner.contents = try picture("spinner-static.png")
        if theme.animation.enabled && !NSWorkspace.shared.accessibilityDisplayShouldReduceMotion {
            let animation = CAKeyframeAnimation(keyPath: "contents")
            animation.values = frames
            animation.calculationMode = .discrete
            animation.duration = theme.boot.cycle_duration
            animation.repeatCount = .infinity
            spinner.add(animation, forKey: "boot")
        }
    }

    required init?(coder: NSCoder) { fatalError("not used") }

    override func layout() {
        super.layout()
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        let height = theme.boot.head_height
        let image = head.contents as! CGImage
        let width = height * CGFloat(image.width) / CGFloat(image.height)
        let size = theme.boot.spinner_size
        let total = height + theme.boot.gap + size
        head.frame = CGRect(x: (bounds.width - width) / 2, y: (bounds.height + total) / 2 - height,
                            width: width, height: height)
        spinner.frame = CGRect(x: (bounds.width - size) / 2, y: (bounds.height - total) / 2,
                               width: size, height: size)
        CATransaction.commit()
    }
}

private extension String {
    var cgColor: CGColor {
        let value = UInt64(dropFirst(), radix: 16)!
        return CGColor(red: CGFloat((value >> 16) & 255) / 255,
                       green: CGFloat((value >> 8) & 255) / 255,
                       blue: CGFloat(value & 255) / 255, alpha: 1)
    }
}
