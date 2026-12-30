// Draws the background of the dmg window (design-system.md): pale blue, soft
// white bubbles, the pulse symbol and an arrow towards Applications.
// Usage: xcrun swift scripts/dmg-background.swift <output.png>
import AppKit

let size = NSSize(width: 660, height: 400)
// Twice the points, so it is sharp on Retina screens.
let rep = NSBitmapImageRep(
  bitmapDataPlanes: nil, pixelsWide: 1320, pixelsHigh: 800, bitsPerSample: 8,
  samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
  bytesPerRow: 0, bitsPerPixel: 0)!
rep.size = size
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
let context = NSGraphicsContext.current!.cgContext
let space = CGColorSpaceCreateDeviceRGB()

func color(_ hex: Int, _ alpha: CGFloat = 1) -> NSColor {
  NSColor(
    deviceRed: CGFloat((hex >> 16) & 255) / 255, green: CGFloat((hex >> 8) & 255) / 255,
    blue: CGFloat(hex & 255) / 255, alpha: alpha)
}
func gradient(_ colors: [NSColor], _ stops: [CGFloat]) -> CGGradient {
  CGGradient(colorsSpace: space, colors: colors.map(\.cgColor) as CFArray, locations: stops)!
}

context.drawLinearGradient(
  gradient([color(0xe8f1ff), color(0xaecbfa)], [0, 1]),
  start: CGPoint(x: 0, y: 400), end: CGPoint(x: 660, y: 0), options: [])

// x, y from the top, radius, opacity, how much of the radius stays solid.
let bubbles: [(CGFloat, CGFloat, CGFloat, CGFloat, CGFloat)] = [
  (40, 50, 110, 0.85, 0.35), (610, 340, 140, 0.9, 0.35), (600, 40, 70, 0.8, 0.55),
  (90, 350, 62, 0.9, 0.7), (330, 385, 95, 0.7, 0.2), (240, 60, 26, 0.95, 0.75),
  (430, 75, 44, 0.65, 0.3), (185, 315, 20, 0.9, 0.7), (505, 345, 30, 0.85, 0.6),
  (30, 210, 24, 0.75, 0.55), (640, 190, 34, 0.75, 0.5), (385, 310, 12, 1, 0.8),
  (150, 110, 11, 1, 0.8), (535, 108, 15, 0.95, 0.75), (270, 330, 7, 1, 0.8),
]
for (x, y, radius, alpha, solid) in bubbles {
  let center = CGPoint(x: x, y: 400 - y)
  context.drawRadialGradient(
    gradient(
      [color(0xffffff, alpha), color(0xffffff, alpha * 0.8), color(0xffffff, 0)],
      [0, solid, 1]),
    startCenter: center, startRadius: 0, endCenter: center, endRadius: radius, options: [])
}

// Symbol B and the name, centred at the top.
let name = NSAttributedString(
  string: "Kinetik",
  attributes: [
    .font: NSFont.systemFont(ofSize: 26, weight: .semibold),
    .foregroundColor: color(0x1c1c1e),
  ])
let side: CGFloat = 40
let left = (size.width - side - 10 - name.size().width) / 2
context.saveGState()
context.translateBy(x: left, y: 400 - 40)
context.scaleBy(x: side / 18, y: -side / 18)
context.translateBy(x: 0, y: -9)
context.setStrokeColor(color(0x0a74ff).cgColor)
context.setLineWidth(1.6)
context.setLineCap(.round)
context.setLineJoin(.round)
context.addPath(
  CGPath(
    roundedRect: CGRect(x: 1.5, y: 2.5, width: 15, height: 13), cornerWidth: 3, cornerHeight: 3,
    transform: nil))
context.addLines(between: [
  CGPoint(x: 4, y: 9.5), CGPoint(x: 6.5, y: 9.5), CGPoint(x: 8, y: 6), CGPoint(x: 10, y: 12),
  CGPoint(x: 11.5, y: 9.5), CGPoint(x: 14, y: 9.5),
])
context.strokePath()
context.restoreGState()
name.draw(at: NSPoint(x: left + side + 10, y: 400 - 40 - name.size().height / 2))

context.setStrokeColor(color(0x0a74ff, 0.85).cgColor)
context.setLineWidth(5)
context.setLineCap(.round)
context.setLineJoin(.round)
let arrow = 400 - 205.0
context.addLines(between: [CGPoint(x: 294, y: arrow), CGPoint(x: 366, y: arrow)])
context.addLines(between: [
  CGPoint(x: 348, y: arrow + 18), CGPoint(x: 366, y: arrow), CGPoint(x: 348, y: arrow - 18),
])
context.strokePath()

try rep.representation(using: .png, properties: [:])!
  .write(to: URL(fileURLWithPath: CommandLine.arguments[1]))
