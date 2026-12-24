// Rattleboard's macOS screen saver. It draws the board, split flaps or flip dots as it's set in
// the app (and as it last was, when the app isn't running), natively, with Core
// Animation layers, from what the Rattleboard app on this Mac is showing (its local feed,
// http://127.0.0.1:7171/rattleboard/saver, see src-tauri/src/saver.rs), or the time and date
// when the app isn't running.
//
// Native rather than a web page: inside macOS's screen saver host (legacyScreenSaver) a web
// view's window never counts as visible, so WebKit suspends the page (no animation, then a
// black screen). Core Animation runs in the window server and isn't held back.
//
// It follows the page the Windows screen saver uses (src/saver.js): the same drum order,
// colours and finishes as src/shared/split-flap.js, the same clock, and the same burn-in care:
// the board drifts a few points every minute, and every five minutes a wave of colour sweeps
// it and every flap turns over its whole drum.

import AppKit
import CoreText
import QuartzCore
import ScreenSaver
import os

private let log = Logger(subsystem: "io.github.slastrina.rattleboard.saver", category: "saver")

// MARK: - Flaps

private enum Flaps {
    static let symbols: [Int: String] = [37: "!", 38: "@", 39: "#", 40: "$", 41: "(", 42: ")", 44: "-", 46: "+", 47: "&", 48: "=",
                                         49: ";", 50: ":", 52: "'", 53: "\"", 54: "%", 55: ",", 56: ".", 59: "/", 60: "?", 62: "°"]
    static let colours: [Int: NSColor] = [63: rgb(0xd93a2f), 64: rgb(0xec7a26), 65: rgb(0xf2c230), 66: rgb(0x2f9a52),
                                          67: rgb(0x2b6bd1), 68: rgb(0x7d4cc2), 69: rgb(0xf3f1ec), 70: rgb(0x0d0d0d)]
    /// Drum order: blank, A–Z, 1–9, 0, punctuation, colour flaps.
    static let drum: [Int] = Array(0...36) + symbols.keys.sorted() + Array(63...71)
    static let index: [Int: Int] = Dictionary(uniqueKeysWithValues: drum.enumerated().map { ($1, $0) })

    static func glyph(_ c: Int) -> String {
        switch c {
        case 1...26: return String(UnicodeScalar(UInt8(64 + c)))
        case 27...35: return String(c - 26)
        case 36: return "0"
        default: return symbols[c] ?? ""
        }
    }

    static func code(_ ch: Character) -> Int {
        let s = String(ch).uppercased()
        guard let u = s.unicodeScalars.first else { return 0 }
        switch u.value {
        case 65...90: return Int(u.value) - 64
        case 49...57: return Int(u.value) - 48 + 26
        case 48: return 36
        default: return symbols.first { $0.value == s }?.key ?? 0
        }
    }
}

private func rgb(_ v: Int, _ a: CGFloat = 1) -> NSColor {
    NSColor(srgbRed: CGFloat((v >> 16) & 255) / 255, green: CGFloat((v >> 8) & 255) / 255, blue: CGFloat(v & 255) / 255, alpha: a)
}

private struct Finish {
    let frame, tile, ink, seam, fill: NSColor
    static let black = Finish(frame: rgb(0x0a0a0a), tile: rgb(0x1c1c1c), ink: rgb(0xf0eee8), seam: NSColor(white: 0, alpha: 0.9), fill: rgb(0xf0eee8))
    static let white = Finish(frame: rgb(0xecebe6), tile: rgb(0xfbfaf7), ink: rgb(0x1c1c1c), seam: NSColor(white: 0, alpha: 0.22), fill: rgb(0x1c1c1c))
}

typealias Grid = [[Int]]

private func blankGrid(_ rows: Int, _ cols: Int) -> Grid { Array(repeating: Array(repeating: 0, count: cols), count: rows) }

// MARK: - The board

/// One flap's faces, drawn once per size and finish.
private final class Faces {
    private var cache: [Int: CGImage] = [:]
    let w: CGFloat, h: CGFloat, scale: CGFloat, finish: Finish, font: NSFont

    init(w: CGFloat, h: CGFloat, scale: CGFloat, finish: Finish) {
        self.w = w; self.h = h; self.scale = scale; self.finish = finish
        let size = (h * 0.6).rounded()
        font = NSFont(name: "BarlowSemiCondensed-SemiBold", size: size) ?? NSFont.systemFont(ofSize: size, weight: .semibold)
    }

    func image(_ code: Int) -> CGImage? {
        if let i = cache[code] { return i }
        let pw = max(1, Int((w * scale).rounded())), ph = max(1, Int((h * scale).rounded()))
        guard let space = CGColorSpace(name: CGColorSpace.sRGB),
              let ctx = CGContext(data: nil, width: pw, height: ph, bitsPerComponent: 8, bytesPerRow: 0,
                                  space: space, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return nil }
        ctx.scaleBy(x: scale, y: scale)
        let fill = code == 71 ? finish.fill : (Flaps.colours[code] ?? finish.tile)
        ctx.setFillColor(fill.cgColor)
        ctx.fill(CGRect(x: 0, y: 0, width: w, height: h))
        let text = Flaps.glyph(code)
        if code < 63, !text.isEmpty {
            let attr = NSAttributedString(string: text, attributes: [.font: font, .foregroundColor: finish.ink])
            let line = CTLineCreateWithAttributedString(attr)
            let width = CTLineGetTypographicBounds(line, nil, nil, nil)
            ctx.textPosition = CGPoint(x: (w - CGFloat(width)) / 2, y: (h - font.capHeight) / 2)
            CTLineDraw(line, ctx)
        }
        let img = ctx.makeImage()
        cache[code] = img
        return img
    }
}

private final class Tile {
    let root = CALayer(), top = CALayer(), bottom = CALayer(), flapTop = CALayer(), flapBottom = CALayer()
    let shade = CAGradientLayer(), seam = CALayer()
    var cur = 0, target = 0
    var nextAt: CFTimeInterval = 0
    let jitter = 0.9 + Double.random(in: 0...0.2)
    let r: Int, c: Int

    init(r: Int, c: Int) {
        self.r = r; self.c = c
        for l in [top, bottom, flapTop, flapBottom] {
            l.contentsGravity = .resize
            root.addSublayer(l)
        }
        // Top halves show the upper half of a face image, bottoms the lower (in a layer's
        // unit coordinates y goes up).
        top.contentsRect = CGRect(x: 0, y: 0.5, width: 1, height: 0.5)
        flapTop.contentsRect = top.contentsRect
        bottom.contentsRect = CGRect(x: 0, y: 0, width: 1, height: 0.5)
        flapBottom.contentsRect = bottom.contentsRect
        flapTop.anchorPoint = CGPoint(x: 0.5, y: 0)      // hinged on its lower edge
        flapBottom.anchorPoint = CGPoint(x: 0.5, y: 1)   // hinged on its upper edge
        flapTop.isHidden = true; flapBottom.isHidden = true
        flapTop.zPosition = 2; flapBottom.zPosition = 2
        shade.zPosition = 1; seam.zPosition = 3
        shade.colors = [NSColor(white: 0, alpha: 0.22).cgColor, NSColor(white: 0, alpha: 0).cgColor]
        shade.startPoint = CGPoint(x: 0.5, y: 1); shade.endPoint = CGPoint(x: 0.5, y: 0.45)
        root.addSublayer(shade); root.addSublayer(seam)
        root.masksToBounds = true
    }

    func layout(_ frame: CGRect, finish: Finish) {
        root.frame = frame
        let w = frame.width, h = frame.height
        root.cornerRadius = max(1.5, w * 0.08)
        var t = CATransform3DIdentity
        t.m34 = -1 / (h * 5)
        root.sublayerTransform = t
        top.frame = CGRect(x: 0, y: h / 2, width: w, height: h / 2)
        bottom.frame = CGRect(x: 0, y: 0, width: w, height: h / 2)
        for f in [flapTop, flapBottom] {
            f.bounds = CGRect(x: 0, y: 0, width: w, height: h / 2)
            f.position = CGPoint(x: w / 2, y: h / 2)
        }
        shade.frame = bottom.frame
        seam.frame = CGRect(x: 0, y: h / 2 - 0.5, width: w, height: 1)
        seam.backgroundColor = finish.seam.cgColor
    }

    /// Straight to where it's going.
    func settle(_ faces: Faces) {
        cur = target
        nextAt = 0
        let img = faces.image(Flaps.drum[cur])
        top.contents = img; bottom.contents = img
        flapTop.isHidden = true; flapBottom.isHidden = true
    }

    /// One flap over, taking `d` seconds.
    func step(_ faces: Faces, _ d: CFTimeInterval) {
        let a = faces.image(Flaps.drum[cur]), ni = (cur + 1) % Flaps.drum.count, b = faces.image(Flaps.drum[ni])
        cur = ni
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        top.contents = b; bottom.contents = a
        flapTop.contents = a; flapBottom.contents = b
        flapTop.isHidden = false; flapBottom.isHidden = false
        // Where they end up: the top flap folded away, the bottom one down flat.
        flapTop.transform = CATransform3DMakeRotation(-.pi / 2, 1, 0, 0)
        flapBottom.transform = CATransform3DIdentity
        CATransaction.commit()

        let half = d / 2
        let fall = CABasicAnimation(keyPath: "transform.rotation.x")
        fall.fromValue = 0
        fall.toValue = -Double.pi / 2
        fall.duration = half
        fall.timingFunction = CAMediaTimingFunction(controlPoints: 0.55, 0, 1, 0.7)
        flapTop.add(fall, forKey: "flip")
        let land = CABasicAnimation(keyPath: "transform.rotation.x")
        land.fromValue = Double.pi / 2
        land.toValue = 0
        land.beginTime = CACurrentMediaTime() + half
        land.duration = half
        land.fillMode = .backwards
        land.timingFunction = CAMediaTimingFunction(name: .easeOut)
        flapBottom.add(land, forKey: "flip")
    }

    /// Once the last step has landed.
    func rest(_ faces: Faces) {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        let img = faces.image(Flaps.drum[cur])
        bottom.contents = img; top.contents = img
        flapTop.isHidden = true; flapBottom.isHidden = true
        CATransaction.commit()
    }
}

// MARK: - Flip dots

/// What the board is made of, kept for when the app isn't running.
private struct Look: Equatable {
    var dots = false, color = "yellow", multi = false, finish = "black"

    private static let store = ScreenSaverDefaults(forModuleWithName: "io.github.slastrina.rattleboard.saver")
    static func kept() -> Look {
        guard let o = store?.dictionary(forKey: "look") else { return Look() }
        return Look(dots: o["dots"] as? Bool ?? false, color: o["color"] as? String ?? "yellow", multi: o["multi"] as? Bool ?? false, finish: o["finish"] as? String ?? "black")
    }
    func keep() {
        Self.store?.set(["dots": dots, "color": color, "multi": multi, "finish": finish] as [String: Any], forKey: "look")
        Self.store?.synchronize()
    }
}

/// A picture for flip dots, as crates/rattleboard-core/src/dots.rs describes it.
private struct Picture: Equatable {
    let width: Int, height: Int, frames: [String], fps: Double, loop: Bool, sync: Bool

    init?(_ v: Any?) {
        guard let o = v as? [String: Any], let w = o["width"] as? Int, let h = o["height"] as? Int, let f = o["frames"] as? [String],
              (1...240).contains(w), (1...96).contains(h), (1...120).contains(f.count) else { return nil }
        width = w; height = h; frames = f
        fps = min(15, max(0.1, (o["fps"] as? Double) ?? 10))
        loop = (o["loop"] as? Bool) ?? true
        sync = (o["sync"] as? Bool) ?? false
    }

    /// The frames in the middle of a W × H board; nil when it's larger than that, or damaged.
    func onto(_ W: Int, _ H: Int, multi: Bool) -> [[UInt8]]? {
        guard width <= W, height <= H else { return nil }
        let ox = (W - width) / 2, oy = (H - height) / 2
        var out: [[UInt8]] = []
        for f in frames {
            guard let data = Data(base64Encoded: f) else { return nil }
            var d = [UInt8](repeating: 0, count: W * H), at = 0
            for b in data {
                let c = b & 15
                guard c <= 8 else { return nil }
                for _ in 0...Int(b >> 4) {
                    guard at < width * height else { return nil }
                    if c != 0 { d[(at / width + oy) * W + at % width + ox] = multi ? c : 1 }
                    at += 1
                }
            }
            guard at == width * height else { return nil }
            out.append(d)
        }
        return out
    }
}

/// The board as dots, following src/shared/flip-dot.js: every character is 6 × 8 of them.
private final class DotPanel {
    static let cellW = 6, cellH = 8, steps = 5
    static let dotSeconds = 0.11, sweepSeconds = 0.42
    private static let codes = Array(1...36) + Flaps.symbols.keys.sorted()
    private static let font = Array("7e1111117e7f494949363e414141227f4141221c7f494949417f090909013e4149497a7f0808087f00417f41002040413f017f081422417f404040407f020c027f7f0408107f3e4141413e7f090909063e4151215e7f09192946464949493101017f01013f4040403f1f2040201f3f4038403f63140814630708700807615149454300427f400042615149462141454b311814127f1027454545393c4a49493001710905033649494936064949291e3e5149453e00005f0000324979413e147f147f14242a7f2a12001c2241000041221c00080808080808083e0808364955225014141414140056360000003636000000000700000007000700231308646200503000000060600000201008040202015109060609090600".utf8)
    private static let glyphs: [Int: [UInt8]] = {
        func hex(_ i: Int) -> UInt8 { UInt8(font[i] < 58 ? font[i] - 48 : font[i] - 87) }
        return Dictionary(uniqueKeysWithValues: codes.enumerated().map { k, c in (c, (0..<5).map { hex(k * 10 + $0 * 2) << 4 | hex(k * 10 + $0 * 2 + 1) }) })
    }()
    private static let lit: [String: Int] = ["yellow": 0xf4d91f, "white": 0xf3f1ec, "green": 0x5fdc4a, "orange": 0xff7a1f, "red": 0xf0402f, "blue": 0x3f9bff]
    private static let colours = [0xe23b2e, 0xf07c22, 0xf4cf2c, 0x35b45c, 0x3a7fe8, 0x9159d8, 0xf3f1ec]

    /// A colour tile's dots: its colour, or on a board of one colour a texture of its own.
    private static func chip(_ code: Int, _ x: Int, _ y: Int, _ multi: Bool) -> UInt8 {
        if code == 70 { return 0 }
        if code == 71 { return 1 }
        if multi { return UInt8(code - 61) }
        switch code {
        case 63: return x % 3 == 1 && y % 4 == 1 ? 0 : 1
        case 64: return (x + 2 * y) % 4 == 0 ? 0 : 1
        case 65: return (x + y) % 2 == 0 ? 1 : 0
        case 66: return y % 2 == 0 ? 1 : 0
        case 67: return x % 2 == 0 ? 1 : 0
        case 68: return (x + y) % 3 == 0 ? 1 : 0
        default: return 1
        }
    }

    static func cells(_ g: Grid, rows: Int, cols: Int, multi: Bool) -> [UInt8] {
        let W = cols * cellW
        var out = [UInt8](repeating: 0, count: W * rows * cellH)
        for r in 0..<rows where r < g.count {
            for c in 0..<cols where c < g[r].count {
                let code = g[r][c], shape = glyphs[code]
                guard shape != nil || (63...71).contains(code) else { continue }
                for y in 0..<cellH {
                    for x in 0..<cellW {
                        out[(r * cellH + y) * W + c * cellW + x] = shape.map { x < 5 ? ($0[x] >> UInt8(y)) & 1 : 0 } ?? chip(code, x, y, multi)
                    }
                }
            }
        }
        return out
    }

    let layer = CALayer(), rows: Int, cols: Int, W: Int, H: Int, pitch: CGFloat
    private let scale: CGFloat
    private var parts: [(layer: CALayer, ctx: CGContext)] = []
    private var sprites: [[CGImage?]] = []
    private let panel = rgb(0x0c0c0d).cgColor
    private var cur: [UInt8], to: [UInt8], at: [CFTimeInterval], took: [CFTimeInterval]
    private var moving: [Int] = []
    private var frames: [[UInt8]] = [], picture: Picture?, began: Date?, changing = false, shownFrame = -1

    init(rows: Int, cols: Int, pitch: CGFloat, scale: CGFloat, color: String) {
        self.rows = rows; self.cols = cols; self.pitch = pitch; self.scale = scale
        W = cols * Self.cellW; H = rows * Self.cellH
        cur = Array(repeating: 0, count: W * H); to = cur
        at = Array(repeating: 0, count: W * H); took = Array(repeating: Self.dotSeconds, count: W * H)
        layer.bounds = CGRect(x: 0, y: 0, width: CGFloat(W) * pitch, height: CGFloat(H) * pitch)
        layer.backgroundColor = panel
        let size = pitch * scale
        for c in [0x1d1e1f, Self.lit[color] ?? 0xf4d91f] + Self.colours {
            sprites.append((0..<Self.steps).map { Self.sprite(rgb(c), $0, size) })
        }
        guard let space = CGColorSpace(name: CGColorSpace.sRGB) else { return }
        let pw = Int((CGFloat(Self.cellW) * size).rounded(.up)), ph = Int((CGFloat(Self.cellH) * size).rounded(.up))
        for r in 0..<rows {
            for c in 0..<cols {
                guard let ctx = CGContext(data: nil, width: pw, height: ph, bitsPerComponent: 8, bytesPerRow: 0, space: space,
                                          bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return }
                let l = CALayer()
                l.contentsScale = scale
                l.frame = CGRect(x: CGFloat(c * Self.cellW) * pitch, y: CGFloat((rows - 1 - r) * Self.cellH) * pitch, width: CGFloat(Self.cellW) * pitch, height: CGFloat(Self.cellH) * pitch)
                layer.addSublayer(l)
                parts.append((l, ctx))
            }
        }
        redraw()
    }

    /// One step of a disc turning over about its diagonal, from flat on (0) to nearly edge on.
    private static func sprite(_ color: NSColor, _ step: Int, _ size: CGFloat) -> CGImage? {
        let px = max(1, Int(size.rounded(.up)))
        guard let space = CGColorSpace(name: CGColorSpace.sRGB),
              let g = CGContext(data: nil, width: px, height: px, bitsPerComponent: 8, bytesPerRow: 0, space: space, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return nil }
        g.translateBy(x: size / 2, y: size / 2)
        g.rotate(by: .pi / 4)
        g.scaleBy(x: 1, y: max(0.12, cos(CGFloat(step) / CGFloat(steps) * .pi / 2)))
        let box = CGRect(x: -size * 0.45, y: -size * 0.45, width: size * 0.9, height: size * 0.9)
        g.setFillColor(color.cgColor)
        g.fillEllipse(in: box)
        g.setFillColor(NSColor(white: 0, alpha: 0.09 * CGFloat(step)).cgColor)
        g.fillEllipse(in: box)
        return g.makeImage()
    }

    private func dot(_ i: Int, _ color: UInt8, _ step: Int) -> Int {
        let x = i % W, y = i / W, part = (y / Self.cellH) * cols + x / Self.cellW
        guard part < parts.count else { return 0 }
        let size = pitch * scale, g = parts[part].ctx
        let box = CGRect(x: CGFloat(x % Self.cellW) * size, y: CGFloat(Self.cellH - 1 - y % Self.cellH) * size, width: size, height: size)
        g.setFillColor(panel)
        g.fill(box)
        if let s = sprites[Int(color)][step] { g.draw(s, in: CGRect(origin: box.origin, size: CGSize(width: s.width, height: s.height))) }
        return part
    }

    private func show(_ touched: Set<Int>) {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        for p in touched where p < parts.count { parts[p].layer.contents = parts[p].ctx.makeImage() }
        CATransaction.commit()
    }

    private func redraw() {
        for i in cur.indices { _ = dot(i, cur[i], 0) }
        show(Set(parts.indices))
    }

    func put(_ grid: Grid, picture: Picture?, multi: Bool, wave: Wave, gap: Double) {
        let drawn = picture?.onto(W, H, multi: multi)
        self.picture = drawn == nil ? nil : picture
        frames = drawn ?? [Self.cells(grid, rows: rows, cols: cols, multi: multi)]
        began = nil
        changing = true
        let now = CACurrentMediaTime(), order = (0..<rows * cols).shuffled()
        // One start for each cell and wave, with a little scatter for each dot
        turn(frame(Date()), took: Self.dotSeconds) { x, y in
            if case .classic = wave { return now + Double(x) / Double(self.W) * (Self.sweepSeconds - 0.06) + Double.random(in: 0...0.06) }
            let r = y / Self.cellH, c = x / Self.cellW
            return now + wave.start(r: r, c: c, cols: self.cols, gap: gap, order: order[r * self.cols + c])
        }
    }

    private func frame(_ now: Date) -> Int {
        guard let p = picture, frames.count > 1 else { return 0 }
        if p.sync { return Int((now.timeIntervalSince1970 * p.fps + 1e-6).rounded(.down)) % frames.count }
        let k = began.map { Int((now.timeIntervalSince($0) * p.fps + 1e-6).rounded(.down)) } ?? 0
        return p.loop ? k % frames.count : min(k, frames.count - 1)
    }

    private func turn(_ k: Int, took t: Double, _ start: (Int, Int) -> CFTimeInterval) {
        shownFrame = k
        let next = frames[k]
        var on = Set(moving)
        for i in next.indices where next[i] != to[i] || (cur[i] != next[i] && !on.contains(i)) {
            to[i] = next[i]
            guard cur[i] != next[i] else { continue }
            at[i] = start(i % W, i / W); took[i] = t
            if on.insert(i).inserted { moving.append(i) }
        }
    }

    func tick() {
        let now = CACurrentMediaTime()
        if !changing, frames.count > 1 {
            let k = frame(Date())
            if k != shownFrame { turn(k, took: min(Self.dotSeconds, 0.48 / (picture?.fps ?? 10))) { _, _ in now } }
        }
        guard !moving.isEmpty else {
            if changing { changing = false; began = Date() }
            return
        }
        var left: [Int] = [], touched = Set<Int>()
        for i in moving {
            let t = (now - at[i]) / took[i]
            if t < 0 { left.append(i); continue }
            if t >= 1 || cur[i] == to[i] { cur[i] = to[i]; touched.insert(dot(i, cur[i], 0)); continue }
            left.append(i)
            let k = t < 0.5 ? t * 2 : 2 - t * 2
            touched.insert(dot(i, t < 0.5 ? cur[i] : to[i], min(Self.steps - 1, Int(k * Double(Self.steps)))))
        }
        moving = left
        show(touched)
    }

    /// Straight to where it's going.
    func settle() {
        cur = to; moving = []
        if changing { changing = false; began = Date() }
        redraw()
    }
}

/// How a message turns over: when each flap starts, in seconds from now.
private enum Wave {
    case classic, column, reverseColumn, edgesToCenter, row, diagonal, random

    static func named(_ s: String?) -> Wave {
        switch s {
        case "column": return .column
        case "reverse-column": return .reverseColumn
        case "edges-to-center": return .edgesToCenter
        case "row": return .row
        case "diagonal": return .diagonal
        case "random": return .random
        default: return .classic
        }
    }

    func start(r: Int, c: Int, cols: Int, gap: Double, order: Int) -> Double {
        let group: Int
        switch self {
        case .classic: return Double(c) * 0.012 + Double.random(in: 0...0.16)
        case .column: group = c
        case .reverseColumn: group = cols - 1 - c
        case .edgesToCenter: group = min(c, cols - 1 - c)
        case .row: group = r
        case .diagonal: group = r + c
        case .random: group = order
        }
        return Double(group) * gap + Double.random(in: 0...min(0.03, gap / 2))
    }
}

private struct View {
    let grid: Grid, rows: Int, cols: Int, finish: String, seq: Int, wave: String?, picture: Picture?
}

// MARK: - The screen saver

@objc(RattleboardSaverView)
final class RattleboardSaverView: ScreenSaverView {
    private static let feed = URL(string: "http://127.0.0.1:7171/rattleboard/saver")!
    private static let registerFont: Void = {
        if let url = Bundle(for: RattleboardSaverView.self).url(forResource: "BarlowSemiCondensed-SemiBold", withExtension: "ttf") {
            CTFontManagerRegisterFontsForURL(url as CFURL, .process, nil)
        }
    }()

    private let stage = CALayer(), board = CALayer(), credit = CATextLayer()
    private var tiles: [Tile] = []
    private var panel: DotPanel?
    private var look = Look.kept(), builtLook = Look()
    private var faces: Faces?
    private var rows = 0, cols = 0, finishName = "", builtFor = CGSize.zero
    private let stepSeconds: CFTimeInterval = 0.062
    private var moving = false
    /// Dismissed: macOS 14 and later can keep calling a screen saver after it's gone (and never
    /// call stopAnimation), so "com.apple.screensaver.willstop" puts it to rest until the
    /// next startAnimation.
    private var resting = false

    private var view: View?
    private var heard = Date.distantPast
    private var shown = ""
    private var wiping = false
    private var started = Date()
    private var lastWipe = Date.distantPast
    private var lastPoll = Date.distantPast
    private var lastDrift = Date.distantPast
    private var driftStep = Double.random(in: 0...1000)
    private var busy = false
    private var waveIndex = Int.random(in: 0..<5)
    private let session: URLSession = {
        let c = URLSessionConfiguration.ephemeral
        c.timeoutIntervalForRequest = 0.8
        c.timeoutIntervalForResource = 0.8
        c.connectionProxyDictionary = [:]
        c.requestCachePolicy = .reloadIgnoringLocalCacheData
        return URLSession(configuration: c)
    }()

    override init?(frame: NSRect, isPreview: Bool) {
        super.init(frame: frame, isPreview: isPreview)
        _ = Self.registerFont
        animationTimeInterval = isPreview ? 0.5 : 1.0 / 30
        wantsLayer = true
        layer?.backgroundColor = NSColor.black.cgColor
        stage.anchorPoint = CGPoint(x: 0.5, y: 0.5)
        stage.addSublayer(board)
        credit.string = "iokig.com"
        credit.font = NSFont.monospacedSystemFont(ofSize: 11, weight: .regular)
        credit.foregroundColor = NSColor(srgbRed: 240 / 255, green: 238 / 255, blue: 232 / 255, alpha: 0.28).cgColor
        credit.alignmentMode = .right
        stage.addSublayer(credit)
        layer?.addSublayer(stage)
        DistributedNotificationCenter.default().addObserver(
            self, selector: #selector(willStop), name: NSNotification.Name("com.apple.screensaver.willstop"), object: nil)
        log.info("init preview=\(isPreview, privacy: .public) size=\(Int(frame.width), privacy: .public)x\(Int(frame.height), privacy: .public)")
    }

    required init?(coder: NSCoder) {
        super.init(coder: coder)
    }

    deinit {
        DistributedNotificationCenter.default().removeObserver(self)
    }

    @objc private func willStop() {
        log.info("willstop preview=\(self.isPreview, privacy: .public)")
        if !isPreview { rest() }
    }

    private func rest() {
        resting = true
        moving = false
        stage.removeAllAnimations()
    }

    override var hasConfigureSheet: Bool { false }
    override var configureSheet: NSWindow? { nil }

    override func startAnimation() {
        super.startAnimation()
        log.info("start preview=\(self.isPreview, privacy: .public)")
        resting = false
        started = Date()
        lastWipe = .distantPast
        render(force: true)
        poll()
    }

    override func stopAnimation() {
        super.stopAnimation()
        rest()
        log.info("stop preview=\(self.isPreview, privacy: .public)")
    }

    override func animateOneFrame() {
        guard !resting else { return }
        let now = Date()
        if bounds.size != builtFor { shown = "" }
        if now.timeIntervalSince(lastPoll) >= 1 { poll() }
        if now.timeIntervalSince(lastDrift) >= 60 { drift() }
        if !isPreview && !wiping {
            // A first wave soon after starting, so every flap turns over at least once; then
            // one every five minutes.
            let due = lastWipe == .distantPast ? now.timeIntervalSince(started) >= 20 : now.timeIntervalSince(lastWipe) >= 300
            if due { wipe() }
        }
        render(force: false)
        tick()
    }

    // MARK: the app's board

    private func poll() {
        lastPoll = Date()
        guard !busy else { return }
        busy = true
        session.dataTask(with: Self.feed) { [weak self] data, response, _ in
            var v: View?, look: Look?
            if let data, (response as? HTTPURLResponse)?.statusCode == 200,
               let o = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any],
               let display = o["display"] as? [[Int]] {
                let rows = (o["rows"] as? Int) ?? display.count
                let cols = (o["cols"] as? Int) ?? (display.first?.count ?? 0)
                let wave = (o["transition"] as? [String: Any])?["strategy"] as? String
                if (1...30).contains(rows) && (1...60).contains(cols) {
                    v = View(grid: display, rows: rows, cols: cols, finish: (o["finish"] as? String) ?? "black", seq: (o["seq"] as? Int) ?? 0, wave: wave, picture: Picture(o["dots"]))
                }
                look = Look(dots: (o["kind"] as? String) == "dots", color: (o["dotColor"] as? String) ?? "yellow", multi: (o["dotMulti"] as? Bool) ?? false,
                            finish: (o["finish"] as? String) == "white" ? "white" : "black")
            }
            DispatchQueue.main.async {
                guard let self else { return }
                self.busy = false
                self.view = v
                if let look, look != self.look { self.look = look; look.keep() }
                if v != nil { self.heard = Date() }
            }
        }.resume()
    }

    // MARK: what to show

    private func clockGrid() -> Grid {
        var g = blankGrid(6, 22)
        let now = Date(), cal = Calendar.current, en = Locale(identifier: "en")
        let fmt = DateFormatter()
        fmt.locale = en
        fmt.dateFormat = "EEEE"
        let day = fmt.string(from: now)
        fmt.dateFormat = "MMMM"
        let month = fmt.string(from: now)
        let date = "\(cal.component(.day, from: now)) \(month) \(cal.component(.year, from: now))"
        let h = cal.component(.hour, from: now), m = String(format: "%02d", cal.component(.minute, from: now))
        let twelve = (DateFormatter.dateFormat(fromTemplate: "j", options: 0, locale: .current) ?? "h").contains("a")
        let time = twelve ? "\(h % 12 == 0 ? 12 : h % 12):\(m) \(h < 12 ? "AM" : "PM")" : String(format: "%02d", h) + ":" + m
        func line(_ r: Int, _ text: String) {
            let t = Array(text.prefix(22)), at = (22 - t.count) / 2
            for (i, ch) in t.enumerated() { g[r][at + i] = Flaps.code(ch) }
        }
        line(1, day); line(2, date); line(4, time)
        return g
    }

    /// The app's board while it's running and showing something, otherwise the clock.
    private func current() -> (grid: Grid, rows: Int, cols: Int, finish: String, key: String, wave: String?, picture: Picture?) {
        if let v = view, Date().timeIntervalSince(heard) < 6, v.grid.contains(where: { $0.contains { $0 != 0 } }) {
            var g = blankGrid(v.rows, v.cols)
            for r in 0..<min(v.rows, v.grid.count) { for c in 0..<min(v.cols, v.grid[r].count) { g[r][c] = v.grid[r][c] } }
            return (g, v.rows, v.cols, v.finish == "white" ? "white" : "black", "app:\(v.seq)", v.wave, v.picture)
        }
        return (clockGrid(), 6, 22, look.finish, "clock", "column", nil)
    }

    /// Changes whenever what's on the board, or what it's made of, does.
    private func signature(_ b: (grid: Grid, rows: Int, cols: Int, finish: String, key: String, wave: String?, picture: Picture?)) -> String {
        let p = b.picture.map { "\($0.frames.count)\($0.fps)\($0.frames.first ?? "")\($0.frames.last ?? "")" } ?? ""
        return "\(b.key)|\(b.grid)|\(b.rows)x\(b.cols)|\(b.finish)|\(look)|\(look.dots ? p : "")"
    }

    private func render(force: Bool) {
        guard !wiping else { return }
        let b = current()
        let key = signature(b)
        guard force || key != shown else { return }
        shown = key
        put(b.grid, picture: b.picture, rows: b.rows, cols: b.cols, finish: b.finish, wave: Wave.named(b.wave), gap: b.key == "clock" ? 0.04 : 0.12)
    }

    // MARK: drawing

    private func build(rows: Int, cols: Int, finish: String) {
        let f = finish == "white" ? Finish.white : Finish.black
        let W = bounds.width, H = bounds.height
        let m = max(isPreview ? 6 : 24, (min(W, H) * 0.1).rounded())
        let minPad: CGFloat = isPreview ? 4 : 22, below: CGFloat = isPreview ? 0 : 40
        func sizes(_ w: CGFloat) -> (h: CGFloat, gx: CGFloat, gy: CGFloat, pad: CGFloat) {
            ((w * 1.42).rounded(), max(1, (w * 0.17).rounded()), max(1, (w * 0.3).rounded()), max(minPad, (w * 1.15).rounded()))
        }
        /// Between dots, on a board of them, at a tile size
        func pitch(_ w: CGFloat) -> CGFloat { max(0.5, (w * 1.17 / 6 * 2).rounded() / 2) }
        func fits(_ w: CGFloat) -> Bool {
            if look.dots {
                let p = pitch(w), pad = sizes(w).pad
                return CGFloat(cols * DotPanel.cellW) * p + 2 * pad <= W - 2 * m && CGFloat(rows * DotPanel.cellH) * p + 2 * pad + below <= H - 2 * m
            }
            let s = sizes(w)
            return CGFloat(cols) * w + CGFloat(cols - 1) * s.gx + 2 * s.pad <= W - 2 * m
                && CGFloat(rows) * s.h + CGFloat(rows - 1) * s.gy + 2 * s.pad + below <= H - 2 * m
        }
        var lo: CGFloat = 2, hi: CGFloat = 1000
        while lo < hi { let mid = ((lo + hi) / 2).rounded(.up); if fits(mid) { lo = mid } else { hi = mid - 1 } }
        let w = lo, s = sizes(w)
        let bw = look.dots ? CGFloat(cols * DotPanel.cellW) * pitch(w) + 2 * s.pad : CGFloat(cols) * w + CGFloat(cols - 1) * s.gx + 2 * s.pad
        let bh = look.dots ? CGFloat(rows * DotPanel.cellH) * pitch(w) + 2 * s.pad : CGFloat(rows) * s.h + CGFloat(rows - 1) * s.gy + 2 * s.pad
        let scale = window?.backingScaleFactor ?? NSScreen.main?.backingScaleFactor ?? 2
        let fs = min(18, max(9, (H / 1080 * 11).rounded())), creditH = isPreview ? 0 : fs + 14

        CATransaction.begin()
        CATransaction.setDisableActions(true)
        board.sublayers?.forEach { $0.removeFromSuperlayer() }
        tiles = []; panel = nil; faces = nil; builtLook = look
        stage.bounds = CGRect(x: 0, y: 0, width: bw, height: bh + creditH)
        stage.position = CGPoint(x: W / 2, y: H / 2)
        board.frame = CGRect(x: 0, y: creditH, width: bw, height: bh)
        board.backgroundColor = f.frame.cgColor
        board.cornerRadius = w * 0.4
        board.shadowOpacity = 0.4
        board.shadowRadius = 24
        board.shadowOffset = CGSize(width: 0, height: -12)
        credit.fontSize = fs
        credit.contentsScale = scale
        credit.frame = CGRect(x: 0, y: 0, width: bw, height: fs + 4)
        credit.isHidden = isPreview
        if look.dots {
            let p = DotPanel(rows: rows, cols: cols, pitch: pitch(w), scale: scale, color: look.color)
            p.layer.position = CGPoint(x: bw / 2, y: bh / 2)
            board.addSublayer(p.layer)
            panel = p
            CATransaction.commit()
            self.rows = rows; self.cols = cols; finishName = finish; builtFor = bounds.size
            log.info("dots \(rows, privacy: .public)x\(cols, privacy: .public) preview=\(self.isPreview, privacy: .public)")
            return
        }
        let faces = Faces(w: w, h: s.h, scale: scale, finish: f)
        self.faces = faces
        for r in 0..<rows {
            for c in 0..<cols {
                let t = Tile(r: r, c: c)
                let x = s.pad + CGFloat(c) * (w + s.gx), y = bh - s.pad - CGFloat(r + 1) * s.h - CGFloat(r) * s.gy
                t.layout(CGRect(x: x, y: y, width: w, height: s.h), finish: f)
                for l in [t.root, t.top, t.bottom, t.flapTop, t.flapBottom, t.shade, t.seam] { l.contentsScale = scale }
                board.addSublayer(t.root)
                tiles.append(t)
                t.settle(faces)
            }
        }
        CATransaction.commit()
        self.rows = rows; self.cols = cols; finishName = finish; builtFor = bounds.size
        log.info("board \(rows, privacy: .public)x\(cols, privacy: .public) tile=\(Int(w), privacy: .public) preview=\(self.isPreview, privacy: .public)")
    }

    private func put(_ grid: Grid, picture: Picture?, rows: Int, cols: Int, finish: String, wave: Wave, gap: Double) {
        if rows != self.rows || cols != self.cols || finish != finishName || (tiles.isEmpty && panel == nil) || look != builtLook || bounds.size != builtFor {
            build(rows: rows, cols: cols, finish: finish)
        }
        if let panel {
            panel.put(grid, picture: picture, multi: look.multi, wave: wave, gap: gap)
            if isPreview { panel.settle() }
            return
        }
        guard let faces else { return }
        let now = CACurrentMediaTime()
        let order = Dictionary(uniqueKeysWithValues: tiles.indices.shuffled().enumerated().map { ($1, $0) })
        for (i, t) in tiles.enumerated() {
            let code = t.r < grid.count && t.c < grid[t.r].count ? grid[t.r][t.c] : 0
            t.target = Flaps.index[code] ?? 0
            t.nextAt = now + wave.start(r: t.r, c: t.c, cols: cols, gap: gap, order: order[i] ?? 0)
        }
        // The preview in System Settings shows the board as it is, without turning.
        if isPreview {
            CATransaction.begin()
            CATransaction.setDisableActions(true)
            tiles.forEach { $0.settle(faces) }
            CATransaction.commit()
            moving = false
        } else {
            moving = true
        }
    }

    /// Each flap that's due turns one step; the host calls this 30 times a second.
    private func tick() {
        if let panel {
            panel.tick()
            if isPreview { panel.settle() }
            return
        }
        guard moving, let faces else { return }
        let now = CACurrentMediaTime()
        var active = false
        for t in tiles {
            if t.cur == t.target {
                // Landed: tidy up once its last flap has come down.
                if t.nextAt > 0 {
                    if now >= t.nextAt { t.rest(faces); t.nextAt = 0 } else { active = true }
                }
                continue
            }
            active = true
            guard now >= t.nextAt else { continue }
            let d = stepSeconds * t.jitter
            t.step(faces, d)
            t.nextAt = t.cur == t.target ? now + d : max(t.nextAt + d, now + d * 0.5)
        }
        moving = active
    }

    // MARK: burn-in care

    private func drift() {
        lastDrift = Date()
        driftStep += 1
        let room = max(8, (min(bounds.width, bounds.height) * 0.05).rounded())
        let x = (sin(driftStep * 0.61) * room).rounded(), y = (cos(driftStep * 0.37) * room * 0.7).rounded()
        let to = CGPoint(x: bounds.width / 2 + x, y: bounds.height / 2 + y)
        if !isPreview {
            let a = CABasicAnimation(keyPath: "position")
            a.fromValue = stage.position
            a.toValue = to
            a.duration = 6
            a.timingFunction = CAMediaTimingFunction(name: .easeInEaseOut)
            stage.add(a, forKey: "drift")
        }
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        stage.position = isPreview ? CGPoint(x: bounds.width / 2, y: bounds.height / 2) : to
        CATransaction.commit()
    }

    private static let rainbow = [63, 64, 65, 66, 67, 68]
    private static let patterns: [(Int, Int, Int, Int) -> Int] = [
        { r, c, _, _ in rainbow[(r + c) % 6] },
        { _, c, _, _ in rainbow[(c / 2) % 6] },
        { r, c, _, _ in rainbow[(r + 6 - (c % 6)) % 6] },
        { r, c, _, _ in (r + c) % 2 == 1 ? 69 : rainbow[r % 6] },
        { r, c, rows, cols in rainbow[Int((abs(Double(c) - Double(cols - 1) / 2) + abs(Double(r) - Double(rows - 1) / 2)) / 1.5) % 6] },
    ]
    private static let waves: [Wave] = [.diagonal, .column, .edgesToCenter, .reverseColumn, .row]

    /// Every flap turns over: a wave of colour, held a moment, then on round the drums back to
    /// what the board shows now (from colour, every flap passes every letter and number).
    private func wipe() {
        wiping = true
        lastWipe = Date()
        let b = current(), p = Self.patterns[waveIndex % Self.patterns.count], wave = Self.waves[waveIndex % Self.waves.count]
        waveIndex += 1
        let g = (0..<b.rows).map { r in (0..<b.cols).map { c in p(r, c, b.rows, b.cols) } }
        log.info("wave")
        put(g, picture: nil, rows: b.rows, cols: b.cols, finish: b.finish, wave: wave, gap: 0.07)
        DispatchQueue.main.asyncAfter(deadline: .now() + 3.5) { [weak self] in
            guard let self else { return }
            self.wiping = false
            let now = self.current()
            self.shown = self.signature(now)
            self.put(now.grid, picture: now.picture, rows: now.rows, cols: now.cols, finish: now.finish, wave: wave, gap: 0.05)
        }
    }
}
