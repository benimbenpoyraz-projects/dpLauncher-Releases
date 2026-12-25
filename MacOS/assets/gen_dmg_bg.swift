import AppKit
import CoreGraphics

func renderBackground(scale: CGFloat, outPath: String) {
    let logicalW: CGFloat = 660
    let logicalH: CGFloat = 400
    let pxW = Int(logicalW * scale)
    let pxH = Int(logicalH * scale)

    let colorSpace = CGColorSpace(name: CGColorSpace.sRGB)!
    let ctx = CGContext(
        data: nil,
        width: pxW,
        height: pxH,
        bitsPerComponent: 8,
        bytesPerRow: 0,
        space: colorSpace,
        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
    )!

    // Flip coordinate system so (0, 0) is top-left (matching Finder layout coordinates)
    ctx.translateBy(x: 0, y: CGFloat(pxH))
    ctx.scaleBy(x: scale, y: -scale)

    // 1. Exact vertical gradient sampled from assets/logo.png
    // Top (#598C15) -> Mid (#A1C50A) -> Bottom (#E7FE00)
    let colors = [
        CGColor(colorSpace: colorSpace, components: [0.351, 0.549, 0.082, 1.0])!,
        CGColor(colorSpace: colorSpace, components: [0.494, 0.663, 0.063, 1.0])!,
        CGColor(colorSpace: colorSpace, components: [0.631, 0.773, 0.039, 1.0])!,
        CGColor(colorSpace: colorSpace, components: [0.769, 0.882, 0.020, 1.0])!,
        CGColor(colorSpace: colorSpace, components: [0.906, 0.996, 0.000, 1.0])!,
    ] as CFArray
    let locations: [CGFloat] = [0.0, 0.25, 0.50, 0.75, 1.0]
    let gradient = CGGradient(colorsSpace: colorSpace, colors: colors, locations: locations)!
    ctx.drawLinearGradient(
        gradient,
        start: CGPoint(x: 0, y: 0),
        end: CGPoint(x: 0, y: logicalH),
        options: []
    )

    // 2. Sleek curved arrow centered between the two big 128px icons (left x=165, right x=495, y=195)
    ctx.saveGState()
    ctx.setShadow(
        offset: CGSize(width: 0, height: -4),
        blur: 10,
        color: CGColor(colorSpace: colorSpace, components: [0.0, 0.0, 0.0, 0.28])!
    )

    let arrowColor = CGColor(colorSpace: colorSpace, components: [1.0, 1.0, 1.0, 0.95])!
    ctx.setStrokeColor(arrowColor)
    ctx.setLineWidth(7.5)
    ctx.setLineCap(.round)
    ctx.setLineJoin(.round)

    // Graceful upward-curving arc from left toward right
    let startPt = CGPoint(x: 266, y: 205)
    let endPt   = CGPoint(x: 392, y: 200)
    let ctrlPt  = CGPoint(x: 330, y: 146)

    let shaft = CGMutablePath()
    shaft.move(to: startPt)
    shaft.addQuadCurve(to: endPt, control: ctrlPt)
    ctx.addPath(shaft)
    ctx.strokePath()

    // Tangent direction at the end of the quadratic curve: endPt - ctrlPt
    let dx = endPt.x - ctrlPt.x
    let dy = endPt.y - ctrlPt.y
    let angle = atan2(dy, dx)

    // Crisp rounded arrowhead aligned with the curve's tangent
    let headLen: CGFloat = 22.0
    let spread: CGFloat = 0.56 // ~32 degrees
    let wing1 = CGPoint(
        x: endPt.x - headLen * cos(angle - spread),
        y: endPt.y - headLen * sin(angle - spread)
    )
    let wing2 = CGPoint(
        x: endPt.x - headLen * cos(angle + spread),
        y: endPt.y - headLen * sin(angle + spread)
    )

    let head = CGMutablePath()
    head.move(to: wing1)
    head.addLine(to: endPt)
    head.addLine(to: wing2)
    ctx.addPath(head)
    ctx.strokePath()

    ctx.restoreGState()

    let cgImage = ctx.makeImage()!
    let rep = NSBitmapImageRep(cgImage: cgImage)
    rep.size = NSSize(width: logicalW, height: logicalH)
    let pngData = rep.representation(using: .png, properties: [:])!
    try! pngData.write(to: URL(fileURLWithPath: outPath))
}

let args = CommandLine.arguments
let out1x = args.count > 1 ? args[1] : "dmg_bg_1x.png"
let out2x = args.count > 2 ? args[2] : "dmg_bg_2x.png"
renderBackground(scale: 1.0, outPath: out1x)
renderBackground(scale: 2.0, outPath: out2x)
print("Generated \(out1x) and \(out2x)")
