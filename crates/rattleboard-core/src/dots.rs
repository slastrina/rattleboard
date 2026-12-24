//! Flip-dot graphics: the picture a board in flip-dot display shows in place of characters.
//!
//! Every character is a 6×8 cell of dots (a 5×7 glyph and a gap), so a 6×22 board is 132×48
//! dots. A message is always characters; it may also carry `dots`, a still or a short clip:
//!
//!   {"characters": [[...]],
//!    "dots": {"width": 132, "height": 48, "frames": ["<base64>", ...],
//!             "fps": 10, "loop": true, "sync": false}}
//!
//! A frame is its dots row by row from the top left, run-length encoded, one byte a run: the
//! run's length less one in the high four bits, its colour in the low four; then base64.
//! Colours: 0 off, 1 lit in the board's own colour, 2–8 red, orange, yellow, green, blue,
//! violet, white. On a single-colour board every colour but 0 is simply lit.
//!
//! `sync` ties a clip to the clock rather than to when it went up: the frame showing is
//! floor(unix time × fps) mod frames, so a 60-frame clip at 1 fps is a seconds hand that is
//! right on every board. Boards showing flaps (and Vestaboards) use the characters.
//!
//! This file is the reference: the renderers (src/shared/flip-dot.js, the macOS screen saver,
//! the phone and TV apps) and script_prelude.js follow it, and the vectors in the community
//! repository's conformance/dots hold them to it.

use crate::vestaboard::Grid;
use base64::Engine as _;
use serde::{Serialize, Serializer};
use serde_json::{json, Value};

pub const CELL_W: usize = 6;
pub const CELL_H: usize = 8;
pub const MAX_WIDTH: usize = crate::vestaboard::MAX_COLS * CELL_W;
pub const MAX_HEIGHT: usize = crate::vestaboard::MAX_ROWS * CELL_H;
pub const MAX_FRAMES: usize = 120;
pub const MIN_FPS: f64 = 0.1;
pub const MAX_FPS: f64 = 15.0;
pub const DEFAULT_FPS: f64 = 10.0;
/// All of a clip's frames together, as base64.
pub const MAX_ENCODED: usize = 384 * 1024;
/// The highest colour.
pub const MAX_COLOR: u8 = 8;
pub const LIT: u8 = 1;

/// How long one dot takes to turn over at normal speed, and how long a message takes to sweep
/// across the board (see flip-dot.js).
pub const DOT_MS: f64 = 110.0;
pub const SWEEP_MS: f64 = 420.0;

/// The characters with a glyph, in the order of `FONT`.
pub const FONT_CHARS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890!@#$()-+&=;:'\"%,./?°";
/// Five columns a glyph, two hex digits each; the lowest bit is the top row.
pub const FONT: &str = concat!(
    "7e1111117e", "7f49494936", "3e41414122", "7f4141221c", "7f49494941", "7f09090901", "3e4149497a", "7f0808087f", "00417f4100", "2040413f01",
    "7f08142241", "7f40404040", "7f020c027f", "7f0408107f", "3e4141413e", "7f09090906", "3e4151215e", "7f09192946", "4649494931", "01017f0101",
    "3f4040403f", "1f2040201f", "3f4038403f", "6314081463", "0708700807", "6151494543",
    "00427f4000", "4261514946", "2141454b31", "1814127f10", "2745454539", "3c4a494930", "0171090503", "3649494936", "064949291e", "3e5149453e",
    "00005f0000", "324979413e", "147f147f14", "242a7f2a12", "001c224100", "0041221c00", "0808080808", "08083e0808", "3649552250", "1414141414",
    "0056360000", "0036360000", "0000070000", "0007000700", "2313086462", "0050300000", "0060600000", "2010080402", "0201510906", "0609090600",
);

/// A glyph's five columns, by flap code; None for blank and the colour chips.
pub fn glyph(code: u8) -> Option<[u8; 5]> {
    let k = FONT_CHARS.chars().position(|c| crate::vestaboard::code(c) == code)?;
    let mut out = [0; 5];
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(&FONT[k * 10 + i * 2..k * 10 + i * 2 + 2], 16).unwrap_or(0);
    }
    Some(out)
}

/// A colour chip's dot at (x, y) of its cell. With `multi`, chips are solid, in their colour.
/// On a single-colour board each has a texture of its own, so a red tile and a green one can
/// still be told apart.
pub fn chip_dot(code: u8, x: usize, y: usize, multi: bool) -> u8 {
    if code == 70 {
        return 0;
    }
    if code == 71 {
        return LIT;
    }
    if multi {
        return code - 63 + 2;
    }
    let on = match code {
        63 => !(x % 3 == 1 && y % 4 == 1),
        64 => (x + 2 * y) % 4 != 0,
        65 => (x + y) % 2 == 0,
        66 => y % 2 == 0,
        67 => x % 2 == 0,
        68 => (x + y) % 3 == 0,
        _ => true,
    };
    on as u8
}

/// Characters as dots: rows × cols cells, row by row.
pub fn cells(g: &Grid, multi: bool) -> Vec<u8> {
    let (rows, cols) = (g.len(), g.first().map_or(0, |r| r.len()));
    let w = cols * CELL_W;
    let mut out = vec![0; w * rows * CELL_H];
    for (r, row) in g.iter().enumerate() {
        for (c, &code) in row.iter().enumerate() {
            let shape = glyph(code);
            for y in 0..CELL_H {
                for x in 0..CELL_W {
                    out[(r * CELL_H + y) * w + c * CELL_W + x] = match (&shape, code) {
                        (Some(s), _) => (x < 5 && s[x] >> y & 1 == 1) as u8,
                        (None, 63..=71) => chip_dot(code, x, y, multi),
                        _ => 0,
                    };
                }
            }
        }
    }
    out
}

/// One frame, encoded.
pub fn encode(dots: &[u8]) -> String {
    let mut out = vec![];
    let mut i = 0;
    while i < dots.len() {
        let mut n = 1;
        while n < 16 && i + n < dots.len() && dots[i + n] == dots[i] {
            n += 1;
        }
        out.push(((n - 1) as u8) << 4 | dots[i]);
        i += n;
    }
    base64::engine::general_purpose::STANDARD.encode(out)
}

/// The dots of an encoded frame of exactly `len` dots.
pub fn decode(s: &str, len: usize) -> Result<Vec<u8>, String> {
    let bytes = base64::engine::general_purpose::STANDARD.decode(s).map_err(|_| "isn't valid base64".to_string())?;
    let mut out = Vec::with_capacity(len);
    for b in bytes {
        let (n, c) = ((b >> 4) as usize + 1, b & 15);
        if c > MAX_COLOR {
            return Err(format!("has an unknown colour {c}"));
        }
        if out.len() + n > len {
            return Err(format!("has more than {len} dots"));
        }
        out.resize(out.len() + n, c);
    }
    if out.len() != len {
        return Err(format!("has {} dots, not {len}", out.len()));
    }
    Ok(out)
}

/// A checked picture or clip.
#[derive(Clone, Debug, PartialEq)]
pub struct Dots {
    pub width: usize,
    pub height: usize,
    pub frames: Vec<String>,
    pub fps: f64,
    pub looping: bool,
    pub sync: bool,
}

impl Serialize for Dots {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.to_json().serialize(s)
    }
}

impl Dots {
    pub fn parse(v: &Value) -> Result<Dots, String> {
        let o = v.as_object().ok_or("dots must be an object like {\"width\", \"height\", \"frames\"}")?;
        let size = |k: &str, max: usize| match o.get(k).and_then(|n| n.as_u64()) {
            Some(n) if (1..=max as u64).contains(&n) => Ok(n as usize),
            _ => Err(format!("dots.{k} must be a whole number from 1 to {max}")),
        };
        let (width, height) = (size("width", MAX_WIDTH)?, size("height", MAX_HEIGHT)?);
        let list = o.get("frames").and_then(|f| f.as_array()).filter(|a| (1..=MAX_FRAMES).contains(&a.len())).ok_or(format!("dots.frames must be a list of 1 to {MAX_FRAMES} frames"))?;
        let mut frames = vec![];
        let mut total = 0;
        for (i, f) in list.iter().enumerate() {
            let f = f.as_str().ok_or(format!("dots.frames[{i}] must be a string"))?;
            total += f.len();
            if total > MAX_ENCODED {
                return Err(format!("The dots are larger than {} KB", MAX_ENCODED / 1024));
            }
            decode(f, width * height).map_err(|e| format!("dots.frames[{i}] {e}"))?;
            frames.push(f.to_string());
        }
        let fps = match o.get("fps") {
            None | Some(Value::Null) => DEFAULT_FPS,
            Some(n) => n.as_f64().filter(|n| (MIN_FPS..=MAX_FPS).contains(n)).ok_or(format!("dots.fps must be from {MIN_FPS} to {MAX_FPS}"))?,
        };
        let flag = |k: &str, def: bool| match o.get(k) {
            None | Some(Value::Null) => Ok(def),
            Some(Value::Bool(b)) => Ok(*b),
            Some(_) => Err(format!("dots.{k} must be true or false")),
        };
        Ok(Dots { width, height, frames, fps, looping: flag("loop", true)?, sync: flag("sync", false)? })
    }

    pub fn to_json(&self) -> Value {
        json!({ "width": self.width, "height": self.height, "frames": self.frames, "fps": self.fps, "loop": self.looping, "sync": self.sync })
    }

    /// Changes whenever the picture does; for "the one you have is still right".
    pub fn key(&self) -> String {
        crate::plugins::hash(&[&self.to_json().to_string()])
    }
}

/// How long a board (of flip dots, or of flaps) takes to change from one message to the next.
pub fn change_ms(dots: bool, from: &Grid, to: &Grid, tr: &crate::vestaboard::Transition, speed: f64) -> u64 {
    if dots {
        turn_ms(from, to, tr, speed)
    } else {
        crate::vestaboard::flip_ms(from, to, tr, speed)
    }
}

/// How long the replica takes to turn from one message to the next, as `vestaboard::flip_ms`
/// is for flaps: staggered transitions keep their pace, anything else sweeps across.
pub fn turn_ms(from: &Grid, to: &Grid, tr: &crate::vestaboard::Transition, speed: f64) -> u64 {
    if from == to {
        return 0;
    }
    let speed = speed.max(0.25);
    let last = tr.last_start(to.len(), to.first().map_or(0, |r| r.len())).unwrap_or(SWEEP_MS / speed);
    (last + DOT_MS / speed + 50.0).ceil() as u64
}

// ---------------------------------------------------------------- drawing

/// A picture being drawn (the built-ins' dot faces). Anything off the edge is left out.
#[derive(Clone)]
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    dots: Vec<u8>,
}

impl Canvas {
    /// The size of a rows × cols board.
    pub fn for_board(rows: usize, cols: usize) -> Canvas {
        let (w, h) = ((cols * CELL_W) as i32, (rows * CELL_H) as i32);
        Canvas { w, h, dots: vec![0; (w * h) as usize] }
    }

    pub fn set(&mut self, x: i32, y: i32, c: u8) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.dots[(y * self.w + x) as usize] = c;
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, c);
            }
        }
    }

    pub fn line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, c: u8) {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0);
        for i in 0..=n as i32 {
            let t = i as f64 / n;
            self.set((x0 + (x1 - x0) * t).round() as i32, (y0 + (y1 - y0) * t).round() as i32, c);
        }
    }

    pub fn disc(&mut self, cx: f64, cy: f64, r: f64, c: u8) {
        for y in (cy - r).floor() as i32..=(cy + r).ceil() as i32 {
            for x in (cx - r).floor() as i32..=(cx + r).ceil() as i32 {
                if (x as f64 - cx).hypot(y as f64 - cy) <= r + 0.3 {
                    self.set(x, y, c);
                }
            }
        }
    }

    pub fn text_width(s: &str, scale: i32) -> i32 {
        (s.chars().count() as i32 * CELL_W as i32 - 1).max(0) * scale
    }

    /// Text with its top left at (x, y), each dot of the font `scale` dots square.
    pub fn text(&mut self, s: &str, x: i32, y: i32, scale: i32, c: u8) {
        for (i, ch) in s.to_uppercase().chars().enumerate() {
            let Some(g) = glyph(crate::vestaboard::code(ch)) else { continue };
            for (gx, col) in g.iter().enumerate() {
                for gy in 0..7 {
                    if col >> gy & 1 == 1 {
                        self.rect(x + (i as i32 * CELL_W as i32 + gx as i32) * scale, y + gy * scale, scale, scale, c);
                    }
                }
            }
        }
    }

    pub fn dots(&self) -> &[u8] {
        &self.dots
    }

    pub fn encode(&self) -> String {
        encode(&self.dots)
    }
}

/// A clip of canvases, all the same size.
pub fn clip(frames: &[Canvas], fps: f64, looping: bool, sync: bool) -> Dots {
    Dots { width: frames[0].w as usize, height: frames[0].h as usize, frames: frames.iter().map(Canvas::encode).collect(), fps, looping, sync }
}

/// Compares `v` with a vector file in tests/conformance/dots, or writes it with
/// RB_WRITE_VECTORS=1 (then run scripts/sync-conformance.sh).
#[cfg(test)]
pub fn vectors(file: &str, v: &Value) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/conformance/dots").join(file);
    if std::env::var("RB_WRITE_VECTORS").is_ok() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, serde_json::to_string_pretty(v).unwrap() + "\n").unwrap();
    }
    let have: Value = serde_json::from_str(&std::fs::read_to_string(&path).expect(file)).unwrap();
    assert!(have == *v, "{file} is out of date: RB_WRITE_VECTORS=1 cargo test vectors");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// conformance/dots/cells.json: characters as dots, on one colour and on many.
    #[test]
    fn cells_vectors() {
        let every: Vec<u8> = (0..=71).collect();
        let grids: Vec<Grid> = vec![every.chunks(12).map(|r| r.to_vec()).collect(), crate::vestaboard::text_layout("Hello, 27° {r}{g}!", 3, 15)];
        let out: Vec<Value> = grids.iter().map(|g| json!({"characters": g, "mono": encode(&cells(g, false)), "multi": encode(&cells(g, true))})).collect();
        vectors("cells.json", &Value::Array(out));
    }

    /// conformance/dots/parse.json: what's accepted, as it's understood, and what isn't.
    #[test]
    fn parse_vectors() {
        let f = encode(&[0, 1, 2, 8]);
        let list = vec![
            json!({"width": 2, "height": 2, "frames": [f]}),
            json!({"width": 2, "height": 2, "frames": [f, f], "fps": 0.5, "loop": false, "sync": true}),
            json!({"width": 2, "height": 2, "frames": [f], "fps": null, "loop": null, "sync": null}),
            json!({"width": 0, "height": 2, "frames": [f]}),
            json!({"width": 241, "height": 2, "frames": [f]}),
            json!({"width": 2, "height": 97, "frames": [f]}),
            json!({"width": 2, "height": 3, "frames": [f]}),
            json!({"width": 2, "height": 1, "frames": [f]}),
            json!({"width": 2, "height": 2, "frames": []}),
            json!({"width": 2, "height": 2, "frames": "x"}),
            json!({"width": 2, "height": 2, "frames": ["not base64"]}),
            json!({"width": 1, "height": 1, "frames": ["CQ=="]}),
            json!({"width": 2, "height": 2, "frames": vec![f.clone(); 121]}),
            json!({"width": 2, "height": 2, "frames": [f], "fps": 16}),
            json!({"width": 2, "height": 2, "frames": [f], "fps": 0.01}),
            json!({"width": 2, "height": 2, "frames": [f], "loop": "yes"}),
            json!([]),
        ];
        let out: Vec<Value> = list.iter().map(|v| match Dots::parse(v) {
            Ok(d) => json!({"dots": v, "ok": d.to_json()}),
            Err(e) => json!({"dots": v, "error": e}),
        }).collect();
        vectors("parse.json", &Value::Array(out));
    }

    #[test]
    fn font_covers_every_character() {
        assert_eq!(FONT.len(), FONT_CHARS.chars().count() * 10);
        for c in 1..=62u8 {
            // 43, 45, 51, 57, 58 and 61 aren't characters.
            assert_eq!(glyph(c).is_some(), ![43, 45, 51, 57, 58, 61].contains(&c), "{c}");
        }
        assert!(glyph(0).is_none() && glyph(63).is_none());
    }

    #[test]
    fn frames_round_trip() {
        let d: Vec<u8> = (0..200).map(|i| if i < 40 { 0 } else { (i % 9) as u8 }).collect();
        assert_eq!(decode(&encode(&d), 200).unwrap(), d);
        assert!(decode(&encode(&d), 199).is_err());
        assert!(decode(&encode(&d), 201).is_err());
        assert!(decode("!!", 1).is_err());
        assert!(decode(&base64::engine::general_purpose::STANDARD.encode([0x0f]), 1).is_err());
    }

    #[test]
    fn checks() {
        let ok = json!({"width": 2, "height": 2, "frames": [encode(&[0, 1, 2, 8])]});
        let d = Dots::parse(&ok).unwrap();
        assert_eq!((d.fps, d.looping, d.sync), (10.0, true, false));
        assert_eq!(Dots::parse(&d.to_json()).unwrap(), d);
        for (k, v) in [("width", json!(3)), ("width", json!(241)), ("height", json!(97)), ("frames", json!([])), ("frames", json!([1])), ("fps", json!(16)), ("fps", json!(0)), ("loop", json!(1)), ("sync", json!("minute"))] {
            let mut bad = ok.clone();
            bad[k] = v;
            assert!(Dots::parse(&bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn chips_differ_on_one_colour() {
        let tex: std::collections::HashSet<Vec<u8>> = (63..=70u8).map(|c| cells(&vec![vec![c]].into(), false)).collect();
        assert_eq!(tex.len(), 8);
        assert!(cells(&vec![vec![66]].into(), true).iter().all(|&d| d == 5));
        assert!(cells(&vec![vec![71]].into(), true).iter().all(|&d| d == 1));
    }
}
