// Draws the 1280x640 picture shown at the top of the README and when the
// repository is shared. Usage: xcrun swift scripts/social-preview.swift <out.png>
import AppKit

let rep = NSBitmapImageRep(
  bitmapDataPlanes: nil, pixelsWide: 1280, pixelsHigh: 640, bitsPerSample: 8,
  samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
  bytesPerRow: 0, bitsPerPixel: 0)!
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
let context = NSGraphicsContext.current!.cgContext

func color(_ hex: Int, _ alpha: CGFloat = 1) -> NSColor {
  NSColor(
    deviceRed: CGFloat((hex >> 16) & 255) / 255, green: CGFloat((hex >> 8) & 255) / 255,
    blue: CGFloat(hex & 255) / 255, alpha: alpha)
}
/// `x`, `y` is the top-left corner of the text; `center` makes `x` its middle.
func text(
  _ string: String, _ x: CGFloat, _ y: CGFloat, _ size: CGFloat, _ weight: NSFont.Weight,
  _ hex: Int, center: Bool = false
) {
  let line = NSAttributedString(
    string: string,
    attributes: [
      .font: NSFont.monospacedDigitSystemFont(ofSize: size, weight: weight),
      .foregroundColor: color(hex),
    ])
  let box = line.size()
  line.draw(at: NSPoint(x: center ? x - box.width / 2 : x, y: 640 - y - box.height))
}

let space = CGColorSpaceCreateDeviceRGB()
context.drawLinearGradient(
  CGGradient(
    colorsSpace: space, colors: [color(0xe8f1ff).cgColor, color(0xaecbfa).cgColor] as CFArray,
    locations: [0, 1])!,
  start: CGPoint(x: 0, y: 640), end: CGPoint(x: 1280, y: 0), options: [])

let icon = NSImage(contentsOfFile: "src-tauri/icons/128x128@2x.png")!
icon.draw(in: NSRect(x: 80, y: 640 - 100 - 130, width: 130, height: 130))
text("Kinetik", 88, 250, 92, .bold, 0x1c1c1e)
text("Your typing speed, live,", 92, 370, 40, .medium, 0x3a3a3f)
text("in the macOS menu bar.", 92, 422, 40, .medium, 0x3a3a3f)
text("Free · Open source · Private", 92, 515, 28, .semibold, 0x0a5fd6)

// An illustration of the mini window, three times its real size.
let card = CGRect(x: 700, y: 640 - 170 - 312, width: 504, height: 312)
context.saveGState()
context.setShadow(
  offset: CGSize(width: 0, height: -18), blur: 50, color: color(0x10284d, 0.35).cgColor)
context.setFillColor(color(0x2a2a2d).cgColor)
context.addPath(CGPath(roundedRect: card, cornerWidth: 36, cornerHeight: 36, transform: nil))
context.fillPath()
context.restoreGState()
for (index, hex) in [0xff5f57, 0xfebc2e, 0x0a84ff].enumerated() {
  color(hex).setFill()
  NSBezierPath(ovalIn: NSRect(x: card.minX + 27 + CGFloat(index) * 60, y: card.maxY - 63, width: 36, height: 36))
    .fill()
}
text("72", card.midX, 245, 140, .semibold, 0xf2f2f4, center: true)
text("W/M", card.midX, 415, 34, .semibold, 0xa1a1a8, center: true)

try rep.representation(using: .png, properties: [:])!
  .write(to: URL(fileURLWithPath: CommandLine.arguments[1]))
