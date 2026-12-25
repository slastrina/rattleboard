//! Pictures and animations described as a list of shapes: what an AI agent sends with the
//! `draw` tool (mcp.rs). The shapes are drawn here into `dots`, so a model never has to spell
//! out (or run-length encode) thousands of dots, or the frames of a clip.
//!
//! Any number in a shape can be a list of keyframes, `"x": [0, 60, 0]`, spread evenly over
//! the time the shape shows: that's the whole of animation.

use crate::dots::{self, Canvas, Dots, CELL_W, LIT};
use base64::Engine as _;
use serde_json::{json, Map, Value};

pub const MAX_SHAPES: usize = 100;
const MAX_KEYS: usize = 32;
const MAX_SPRITE_FRAMES: usize = 16;
/// Coordinates further out than this are drawn as if they were here (well off any board).
const FAR: f64 = 1000.0;
pub const MAX_SECONDS: f64 = 60.0;

/// The colours by name, with the letter each has in a `pixels` row.
pub const COLORS: [(&str, char, u8); 9] = [
    ("off", '.', 0),
    ("lit", '#', LIT),
    ("red", 'r', 2),
    ("orange", 'o', 3),
    ("yellow", 'y', 4),
    ("green", 'g', 5),
    ("blue", 'b', 6),
    ("violet", 'v', 7),
    ("white", 'w', 8),
];

/// A number, or keyframes for one.
#[derive(Clone, Debug, PartialEq)]
struct Num(Vec<f64>);

#[derive(Clone, Copy, PartialEq)]
enum Ease {
    Linear,
    Smooth,
    Step,
}

impl Num {
    /// Its value `t` (0 to 1) of the way through.
    fn at(&self, t: f64, ease: Ease) -> f64 {
        let k = &self.0;
        if k.len() == 1 {
            return k[0];
        }
        if ease == Ease::Step {
            return k[((t * k.len() as f64) as usize).min(k.len() - 1)];
        }
        let p = t.clamp(0.0, 1.0) * (k.len() - 1) as f64;
        let i = (p as usize).min(k.len() - 2);
        let f = p - i as f64;
        let f = if ease == Ease::Smooth { f * f * (3.0 - 2.0 * f) } else { f };
        k[i] + (k[i + 1] - k[i]) * f
    }
    fn moves(&self) -> bool {
        self.0.iter().any(|v| *v != self.0[0])
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Align {
    Left,
    Center,
    Right,
}

enum Kind {
    /// x and y may be left out: centred
    Text { text: Vec<String>, x: Option<Num>, y: Option<Num>, scale: i32, align: Align },
    Rect { x: Num, y: Num, w: Num, h: Num, fill: bool },
    Line { x: Num, y: Num, x2: Num, y2: Num, thickness: i32 },
    Circle { x: Num, y: Num, r: Num, fill: bool },
    Pixels { x: Option<Num>, y: Option<Num>, scale: i32, frames: Vec<Vec<Vec<Option<u8>>>>, every: f64 },
}

struct Shape {
    kind: Kind,
    color: u8,
    ease: Ease,
    from: f64,
    until: f64,
}

/// A drawing, checked.
pub struct Drawing {
    shapes: Vec<Shape>,
    /// How long the clip is; 0 for a still
    pub seconds: f64,
    pub fps: f64,
    pub looping: bool,
}

struct Fields<'a>(&'a Map<String, Value>, String);

impl Fields<'_> {
    fn get(&self, k: &str) -> Option<&Value> {
        self.0.get(k).filter(|v| !v.is_null())
    }
    fn num(&self, k: &str) -> Result<Option<Num>, String> {
        let bad = || format!("{}.{k} must be a number, or a list of 1 to {MAX_KEYS} numbers to move through", self.1);
        let one = |v: &Value| v.as_f64().map(|n| n.clamp(-FAR, FAR)).ok_or_else(bad);
        match self.get(k) {
            None => Ok(None),
            Some(Value::Array(a)) if (1..=MAX_KEYS).contains(&a.len()) => Ok(Some(Num(a.iter().map(one).collect::<Result<_, _>>()?))),
            Some(v) => Ok(Some(Num(vec![one(v)?]))),
        }
    }
    fn need(&self, k: &str) -> Result<Num, String> {
        self.num(k)?.ok_or_else(|| format!("{} needs {k}", self.1))
    }
    fn or(&self, k: &str, def: f64) -> Result<Num, String> {
        Ok(self.num(k)?.unwrap_or(Num(vec![def])))
    }
    /// A plain number, not keyframes
    fn plain(&self, k: &str, def: f64, (lo, hi): (f64, f64)) -> Result<f64, String> {
        match self.get(k) {
            None => Ok(def),
            Some(v) => v.as_f64().filter(|n| (lo..=hi).contains(n)).ok_or_else(|| format!("{}.{k} must be a number from {lo} to {hi}", self.1)),
        }
    }
    fn word<'v>(&'v self, k: &str) -> Result<Option<&'v str>, String> {
        match self.get(k) {
            None => Ok(None),
            Some(Value::String(s)) => Ok(Some(s.trim())),
            Some(_) => Err(format!("{}.{k} must be a string", self.1)),
        }
    }
    fn flag(&self, k: &str, def: bool) -> Result<bool, String> {
        match self.get(k) {
            None => Ok(def),
            Some(v) => v.as_bool().ok_or_else(|| format!("{}.{k} must be true or false", self.1)),
        }
    }
    fn known(&self, keys: &[&str]) -> Result<(), String> {
        match self.0.keys().find(|k| !keys.contains(&k.as_str()) && !COMMON.contains(&k.as_str())) {
            Some(k) => Err(format!("{} has no \"{k}\"; it takes {}, {}", self.1, keys.join(", "), COMMON[1..].join(", "))),
            None => Ok(()),
        }
    }
}

const COMMON: [&str; 5] = ["type", "color", "ease", "from", "until"];

fn color(name: &str) -> Result<u8, String> {
    COLORS
        .iter()
        .find(|c| c.0.eq_ignore_ascii_case(name))
        .map(|c| c.2)
        .ok_or_else(|| format!("Unknown color \"{name}\"; use one of {}", COLORS.map(|c| c.0).join(", ")))
}

/// One sprite: rows of letters. A space leaves what's behind it alone.
fn sprite(v: &Value, own: u8, at: &str) -> Result<Vec<Vec<Option<u8>>>, String> {
    let bad = || format!("{at} must be a list of 1 to {} strings, one a row of dots", dots::MAX_HEIGHT);
    let rows = v.as_array().filter(|a| (1..=dots::MAX_HEIGHT).contains(&a.len())).ok_or_else(bad)?;
    rows.iter()
        .map(|r| {
            let r = r.as_str().ok_or_else(bad)?;
            if r.chars().count() > dots::MAX_WIDTH {
                return Err(format!("A row of {at} is wider than {} dots", dots::MAX_WIDTH));
            }
            r.chars()
                .map(|c| match c {
                    ' ' => Ok(None),
                    '#' => Ok(Some(own)),
                    _ => COLORS
                        .iter()
                        .find(|k| k.1 == c.to_ascii_lowercase())
                        .map(|k| Some(k.2))
                        .ok_or_else(|| format!("{at} has an unknown character \"{c}\"; use a space (see-through), . (off), # (the shape's color) or r o y g b v w")),
                })
                .collect()
        })
        .collect()
}

impl Shape {
    fn parse(v: &Value, i: usize, seconds: f64) -> Result<Shape, String> {
        let at = format!("shapes[{i}]");
        let f = Fields(v.as_object().ok_or_else(|| format!("{at} must be an object like {{\"type\": \"text\", \"text\": \"HI\"}}"))?, at.clone());
        let own = f.word("color")?.map(color).transpose().map_err(|e| format!("{at}: {e}"))?.unwrap_or(LIT);
        let kind = match f.word("type")?.unwrap_or("") {
            "text" => {
                f.known(&["text", "x", "y", "scale", "align"])?;
                let text = f.word("text")?.filter(|t| !t.is_empty()).ok_or_else(|| format!("{at} needs text"))?;
                if text.chars().count() > 200 {
                    return Err(format!("{at}.text is up to 200 characters"));
                }
                let x = f.num("x")?;
                let align = match f.word("align")? {
                    None if x.is_none() => Align::Center,
                    None | Some("left") => Align::Left,
                    Some("center") => Align::Center,
                    Some("right") => Align::Right,
                    Some(a) => return Err(format!("{at}.align is left, center or right, not \"{a}\"")),
                };
                Kind::Text { text: text.replace("\\n", "\n").lines().map(|l| l.trim_end().to_string()).collect(), x, y: f.num("y")?, scale: f.plain("scale", 1.0, (1.0, 12.0))? as i32, align }
            }
            "rect" => {
                f.known(&["x", "y", "w", "h", "fill"])?;
                Kind::Rect { x: f.need("x")?, y: f.need("y")?, w: f.need("w")?, h: f.need("h")?, fill: f.flag("fill", true)? }
            }
            "line" => {
                f.known(&["x", "y", "x2", "y2", "thickness"])?;
                Kind::Line { x: f.need("x")?, y: f.need("y")?, x2: f.need("x2")?, y2: f.need("y2")?, thickness: f.plain("thickness", 1.0, (1.0, 8.0))? as i32 }
            }
            "circle" => {
                f.known(&["x", "y", "r", "fill"])?;
                Kind::Circle { x: f.need("x")?, y: f.need("y")?, r: f.or("r", 5.0)?, fill: f.flag("fill", true)? }
            }
            "pixels" => {
                f.known(&["rows", "frames", "every", "x", "y", "scale"])?;
                let frames = match (f.get("frames"), f.get("rows")) {
                    (Some(Value::Array(a)), _) if (1..=MAX_SPRITE_FRAMES).contains(&a.len()) => a.iter().enumerate().map(|(n, s)| sprite(s, own, &format!("{at}.frames[{n}]"))).collect::<Result<_, _>>()?,
                    (Some(_), _) => return Err(format!("{at}.frames must be a list of 1 to {MAX_SPRITE_FRAMES} pictures, each a list of rows")),
                    (None, Some(r)) => vec![sprite(r, own, &format!("{at}.rows"))?],
                    (None, None) => return Err(format!("{at} needs rows: a list of strings, one a row of dots")),
                };
                Kind::Pixels { x: f.num("x")?, y: f.num("y")?, scale: f.plain("scale", 1.0, (1.0, 12.0))? as i32, frames, every: f.plain("every", 0.25, (0.05, MAX_SECONDS))? }
            }
            "" => return Err(format!("{at} needs a type: text, rect, line, circle or pixels")),
            t => return Err(format!("{at} has an unknown type \"{t}\"; use text, rect, line, circle or pixels")),
        };
        let ease = match f.word("ease")? {
            None | Some("linear") => Ease::Linear,
            Some("smooth") => Ease::Smooth,
            Some("step") => Ease::Step,
            Some(e) => return Err(format!("{at}.ease is linear, smooth or step, not \"{e}\"")),
        };
        let from = f.plain("from", 0.0, (0.0, MAX_SECONDS))?;
        let until = f.plain("until", seconds.max(from), (0.0, MAX_SECONDS))?;
        if seconds > 0.0 && until <= from {
            return Err(format!("{at}.until must be later than from (and from earlier than the animation's {seconds} seconds)"));
        }
        Ok(Shape { kind, color: own, ease, from, until })
    }

    fn animated(&self) -> bool {
        let m = |l: &[&Num]| l.iter().any(|n| n.moves());
        let o = |n: &Option<Num>| n.as_ref().is_some_and(Num::moves);
        match &self.kind {
            Kind::Text { x, y, .. } => o(x) || o(y),
            Kind::Rect { x, y, w, h, .. } => m(&[x, y, w, h]),
            Kind::Line { x, y, x2, y2, .. } => m(&[x, y, x2, y2]),
            Kind::Circle { x, y, r, .. } => m(&[x, y, r]),
            Kind::Pixels { x, y, frames, .. } => o(x) || o(y) || frames.len() > 1,
        }
    }

    /// Draws it as it is `s` seconds in; `last` is the last moment drawn of a clip that
    /// stops there, which lands on the final keyframe.
    fn draw(&self, c: &mut Canvas, s: f64, clip: f64, last: Option<f64>) {
        let still = clip <= 0.0;
        if !still && (s < self.from || (s >= self.until && self.until < clip)) {
            return;
        }
        let end = last.filter(|l| self.until >= clip && *l > self.from).unwrap_or(self.until);
        let t = if still || end <= self.from { 0.0 } else { ((s - self.from) / (end - self.from)).clamp(0.0, 1.0) };
        let at = |n: &Num| n.at(t, self.ease).round() as i32;
        let col = self.color;
        match &self.kind {
            Kind::Text { text, x, y, scale, align } => {
                let line = 8 * scale;
                let top = y.as_ref().map(at).unwrap_or((c.h - (text.len() as i32 * line - scale)).div_euclid(2));
                for (i, l) in text.iter().enumerate() {
                    let w = Canvas::text_width(l, *scale);
                    let x = x.as_ref().map(at).unwrap_or(match align {
                        Align::Left => 0,
                        Align::Center => c.w / 2,
                        Align::Right => c.w,
                    });
                    let x = match align {
                        Align::Left => x,
                        Align::Center => x - w.div_euclid(2),
                        Align::Right => x - w,
                    };
                    c.text(l, x, top + i as i32 * line, *scale, col);
                }
            }
            Kind::Rect { x, y, w, h, fill } => {
                let (x, y, w, h) = (at(x), at(y), at(w), at(h));
                if *fill {
                    c.rect(x, y, w, h, col);
                } else if w > 0 && h > 0 {
                    c.rect(x, y, w, 1, col);
                    c.rect(x, y + h - 1, w, 1, col);
                    c.rect(x, y, 1, h, col);
                    c.rect(x + w - 1, y, 1, h, col);
                }
            }
            Kind::Line { x, y, x2, y2, thickness } => {
                let (x, y, x2, y2) = (x.at(t, self.ease), y.at(t, self.ease), x2.at(t, self.ease), y2.at(t, self.ease));
                let n = (x2 - x).abs().max((y2 - y).abs()).ceil().max(1.0);
                for i in 0..=n as i32 {
                    let f = i as f64 / n;
                    let (px, py) = ((x + (x2 - x) * f).round() as i32, (y + (y2 - y) * f).round() as i32);
                    c.rect(px - (thickness - 1) / 2, py - (thickness - 1) / 2, *thickness, *thickness, col);
                }
            }
            Kind::Circle { x, y, r, fill } => {
                let (cx, cy, r) = (x.at(t, self.ease), y.at(t, self.ease), r.at(t, self.ease));
                if r <= 0.0 {
                    return;
                }
                let span = |mid: f64, max: i32| ((mid - r).floor() - 1.0).max(0.0) as i32..=((mid + r).ceil() + 1.0).min(max as f64 - 1.0) as i32;
                for py in span(cy, c.h) {
                    for px in span(cx, c.w) {
                        let d = (px as f64 - cx).hypot(py as f64 - cy);
                        if if *fill { d <= r + 0.3 } else { (d - r).abs() < 0.5 } {
                            c.set(px, py, col);
                        }
                    }
                }
            }
            Kind::Pixels { x, y, scale, frames, every } => {
                let f = &frames[((s - self.from).max(0.0) / every + 1e-6) as usize % frames.len()];
                let w = f.iter().map(|r| r.len()).max().unwrap_or(0) as i32 * scale;
                let x = x.as_ref().map(at).unwrap_or((c.w - w).div_euclid(2));
                let y = y.as_ref().map(at).unwrap_or((c.h - f.len() as i32 * scale).div_euclid(2));
                for (j, row) in f.iter().enumerate() {
                    for (i, d) in row.iter().enumerate() {
                        if let Some(d) = d {
                            c.rect(x + i as i32 * scale, y + j as i32 * scale, *scale, *scale, *d);
                        }
                    }
                }
            }
        }
    }
}

impl Drawing {
    /// The tool's `shapes`, `duration`, `fps` and `loop`.
    pub fn parse(o: &Map<String, Value>) -> Result<Drawing, String> {
        let f = Fields(o, "draw".into());
        let list = o
            .get("shapes")
            .and_then(|s| s.as_array())
            .filter(|a| (1..=MAX_SHAPES).contains(&a.len()))
            .ok_or(format!("shapes is required: a list of 1 to {MAX_SHAPES} shapes, drawn in order"))?;
        let given = f.plain("duration", 0.0, (0.0, MAX_SECONDS))?;
        let shapes = |s: f64| list.iter().enumerate().map(|(i, v)| Shape::parse(v, i, s)).collect::<Result<Vec<_>, _>>();
        // Something that moves with no duration: a few seconds of it.
        let seconds = if given == 0.0 && (shapes(MAX_SECONDS)?.iter().any(|s| s.animated() || s.from > 0.0 || s.until < MAX_SECONDS)) { 4.0 } else { given };
        let shapes = shapes(seconds)?;
        let most = dots::MAX_FRAMES as f64;
        let fps = match f.get("fps") {
            Some(_) => f.plain("fps", dots::DEFAULT_FPS, (dots::MIN_FPS, dots::MAX_FPS))?,
            None => dots::DEFAULT_FPS,
        };
        let fps = if seconds > 0.0 { fps.min(most / seconds) } else { fps };
        Ok(Drawing { shapes, seconds, fps, looping: f.flag("loop", true)? })
    }

    /// Its frames on a board of rows × cols characters.
    pub fn frames(&self, rows: usize, cols: usize) -> Vec<Canvas> {
        let n = if self.seconds > 0.0 { ((self.seconds * self.fps).round() as usize).clamp(1, dots::MAX_FRAMES) } else { 1 };
        // A loop runs up to its end and starts over, so keyframes that end where they began
        // (or a whole board further on) join up; one that stops reaches the end.
        let last = (!self.looping && n > 1).then(|| (n - 1) as f64 / self.fps);
        (0..n)
            .map(|i| {
                let mut c = Canvas::for_board(rows, cols);
                for s in &self.shapes {
                    s.draw(&mut c, i as f64 / self.fps, self.seconds, last);
                }
                c
            })
            .collect()
    }

    /// Text that's too wide for the board and stays put, so part of it is never seen.
    pub fn cut_off(&self, cols: usize) -> Option<String> {
        let w = (cols * CELL_W) as i32;
        self.shapes.iter().find_map(|s| match &s.kind {
            Kind::Text { text, x, scale, .. } if !x.as_ref().is_some_and(Num::moves) => text.iter().find(|l| Canvas::text_width(l, *scale) > w).cloned(),
            _ => None,
        })
    }

    pub fn colored(&self) -> bool {
        self.shapes.iter().any(|s| {
            s.color > LIT || matches!(&s.kind, Kind::Pixels { frames, .. } if frames.iter().flatten().flatten().any(|d| d.is_some_and(|d| d > LIT)))
        })
    }
}

/// The clip for the board, checked as any message's is.
pub fn dots_of(d: &Drawing, frames: &[Canvas]) -> Result<Dots, String> {
    let out = dots::clip(frames, d.fps, d.looping, false);
    Dots::parse(&out.to_json()).map_err(|e| format!("{e}. Use a shorter duration, a lower fps or a simpler picture"))
}

/// What it looks like, as a PNG for the model to see: the still, or four moments of a clip
/// (across, then down). `multi`: the board shows colours.
pub fn preview(frames: &[Canvas], multi: bool) -> String {
    const PX: usize = 3;
    const GAP: usize = 9;
    let pick: Vec<&Canvas> = if frames.len() < 4 { vec![&frames[0]] } else { (0..4).map(|i| &frames[i * (frames.len() - 1) / 3]).collect() };
    let across = if pick.len() > 1 { 2 } else { 1 };
    let (fw, fh) = (pick[0].w as usize * PX, pick[0].h as usize * PX);
    let (w, h) = (fw * across + GAP * (across - 1), fh * across + GAP * (across - 1));
    // Palette: 0-8 the dots' colours, 9 the board behind them, 10 the gap between moments.
    let mut px = vec![10u8; w * h];
    for (i, c) in pick.iter().enumerate() {
        let (ox, oy) = (i % across * (fw + GAP), i / across * (fh + GAP));
        for y in 0..fh {
            for x in 0..fw {
                let d = c.dots()[y / PX * c.w as usize + x / PX];
                let d = if multi || d == 0 { d } else { LIT };
                px[(oy + y) * w + ox + x] = if x % PX == PX - 1 || y % PX == PX - 1 { 9 } else { d };
            }
        }
    }
    const PALETTE: [[u8; 3]; 11] =
        [[34, 34, 34], [245, 210, 60], [220, 50, 47], [240, 130, 40], [245, 210, 60], [60, 180, 90], [60, 120, 230], [150, 90, 210], [245, 245, 245], [16, 16, 16], [90, 90, 90]];
    base64::engine::general_purpose::STANDARD.encode(png(w, h, &px, &PALETTE))
}

fn png(w: usize, h: usize, px: &[u8], palette: &[[u8; 3]]) -> Vec<u8> {
    use std::io::Write;
    let mut raw = Vec::with_capacity((w / 2 + 2) * h);
    for row in px.chunks(w) {
        raw.push(0);
        raw.extend(row.chunks(2).map(|p| p[0] << 4 | p.get(1).unwrap_or(&0)));
    }
    let mut z = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::default());
    z.write_all(&raw).expect("in memory");
    let mut head = vec![];
    head.extend((w as u32).to_be_bytes());
    head.extend((h as u32).to_be_bytes());
    head.extend([4, 3, 0, 0, 0]);
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    for (name, data) in [(b"IHDR", head), (b"PLTE", palette.concat()), (b"IDAT", z.finish().expect("in memory")), (b"IEND", vec![])] {
        out.extend((data.len() as u32).to_be_bytes());
        let mut crc = flate2::Crc::new();
        crc.update(name);
        crc.update(&data);
        out.extend(name);
        out.extend(&data);
        out.extend(crc.sum().to_be_bytes());
    }
    out
}

/// The tool's schema for `shapes`.
pub fn shapes_schema() -> Value {
    let num = |what: &str| json!({ "anyOf": [{ "type": "number" }, { "type": "array", "items": { "type": "number" }, "minItems": 1, "maxItems": MAX_KEYS }], "description": what });
    let rows = json!({ "type": "array", "items": { "type": "string" } });
    json!({
        "type": "array", "minItems": 1, "maxItems": MAX_SHAPES,
        "description": "Shapes, drawn in order, later ones on top. Any of x, y, x2, y2, w, h and r can be a list of numbers to animate it.",
        "items": {
            "type": "object",
            "properties": {
                "type": { "type": "string", "enum": ["text", "rect", "line", "circle", "pixels"] },
                "text": { "type": "string", "description": "text: the words (same characters as send_message). A line break starts a new line, 8 dots x scale lower." },
                "x": num("Left edge (circle: centre; text: as align says). Leave out x or y for text and pixels to centre them on the board."),
                "y": num("Top edge (circle: centre)."),
                "x2": num("line: the other end."),
                "y2": num("line: the other end."),
                "w": num("rect: width in dots. Animate it for a progress bar."),
                "h": num("rect: height in dots."),
                "r": num("circle: radius in dots (default 5)."),
                "scale": { "type": "integer", "minimum": 1, "maximum": 12, "description": "text, pixels: how many times bigger (default 1). A character is 5x7 dots plus a gap of 1, times scale." },
                "align": { "type": "string", "enum": ["left", "center", "right"], "description": "text: what x is, its left edge, middle or right edge." },
                "fill": { "type": "boolean", "description": "rect, circle: solid (default) or just the outline." },
                "thickness": { "type": "integer", "minimum": 1, "maximum": 8, "description": "line: in dots (default 1)." },
                "rows": { "type": "array", "items": { "type": "string" }, "description": "pixels: a picture as strings, one a row, one character a dot: space see-through, . off, # the shape's color, or r o y g b v w (red orange yellow green blue violet white)." },
                "frames": { "type": "array", "maxItems": MAX_SPRITE_FRAMES, "items": rows, "description": "pixels: several pictures instead of rows, shown in turn (a walking figure, a blinking eye)." },
                "every": { "type": "number", "minimum": 0.05, "maximum": MAX_SECONDS, "description": "pixels: seconds each of frames shows (default 0.25)." },
                "color": { "type": "string", "enum": COLORS.map(|c| c.0), "description": "lit (default) is the board's own colour; off clears dots. Many boards have one colour, where every colour but off looks the same, so never rely on colour alone." },
                "ease": { "type": "string", "enum": ["linear", "smooth", "step"], "description": "How it moves between its numbers (default linear); step jumps, for ticks and blinks." },
                "from": { "type": "number", "minimum": 0, "maximum": MAX_SECONDS, "description": "Seconds into the animation when it appears (default 0)." },
                "until": { "type": "number", "minimum": 0, "maximum": MAX_SECONDS, "description": "Seconds into the animation when it goes (default: the end). Its lists of numbers are spread over from..until." }
            },
            "required": ["type"],
            "additionalProperties": false
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(v: Value) -> Result<Drawing, String> {
        Drawing::parse(v.as_object().unwrap())
    }
    fn lit(c: &Canvas) -> Vec<(usize, usize, u8)> {
        c.dots().iter().enumerate().filter(|(_, d)| **d != 0).map(|(i, d)| (i % c.w as usize, i / c.w as usize, *d)).collect()
    }

    #[test]
    fn stills() {
        let d = draw(json!({"shapes": [
            {"type": "rect", "x": 0, "y": 0, "w": 4, "h": 3, "fill": false, "color": "red"},
            {"type": "pixels", "x": 10, "y": 0, "rows": ["#g", " ."], "color": "blue"},
            {"type": "line", "x": 20, "y": 5, "x2": 23, "y2": 5},
            {"type": "circle", "x": 40, "y": 10, "r": 1}
        ]})).unwrap();
        let f = d.frames(6, 22);
        assert_eq!((f.len(), f[0].w, f[0].h), (1, 132, 48));
        let l = lit(&f[0]);
        assert_eq!(l.iter().filter(|p| p.2 == 2).count(), 10);
        assert!(l.contains(&(10, 0, 6)) && l.contains(&(11, 0, 5)));
        assert_eq!(l.iter().filter(|p| p.1 == 5 && p.2 == 1).count(), 4);
        assert_eq!(l.iter().filter(|p| p.0 >= 39).count(), 5);
        // Text goes in the middle by itself.
        let f = draw(json!({"shapes": [{"type": "text", "text": "HI", "scale": 2}]})).unwrap().frames(6, 22);
        let l = lit(&f[0]);
        let (x0, x1) = (l.iter().map(|p| p.0).min().unwrap(), l.iter().map(|p| p.0).max().unwrap());
        let (y0, y1) = (l.iter().map(|p| p.1).min().unwrap(), l.iter().map(|p| p.1).max().unwrap());
        assert!((x0 as i32 - (131 - x1 as i32)).abs() <= 3 && (y0 as i32 - (47 - y1 as i32)).abs() <= 2, "{x0} {x1} {y0} {y1}");
    }

    #[test]
    fn movement() {
        let ball = |extra: Value| {
            let mut v = json!({"duration": 1, "fps": 10, "shapes": [{"type": "rect", "x": [0, 100], "y": 0, "w": 1, "h": 1}]});
            v.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
            draw(v).unwrap()
        };
        let xs = |d: &Drawing| d.frames(6, 22).iter().map(|c| lit(c)[0].0).collect::<Vec<_>>();
        // A loop stops one step short, so it joins up with its start; one that ends gets there.
        assert_eq!(xs(&ball(json!({}))), (0..10).map(|i| i * 10).collect::<Vec<_>>());
        let once = xs(&ball(json!({"loop": false})));
        assert_eq!((once[0], once[9]), (0, 100));
        // Nothing said about how long: a few seconds.
        let d = draw(json!({"shapes": [{"type": "circle", "x": [0, 9], "y": 5}]})).unwrap();
        assert_eq!((d.seconds, d.frames(3, 15).len()), (4.0, 40));
        // Long ones slow down rather than fail.
        let d = draw(json!({"duration": 60, "shapes": [{"type": "circle", "x": [0, 9], "y": 5}]})).unwrap();
        assert_eq!((d.fps, d.frames(6, 22).len()), (2.0, 120));
        // from and until, and sprites in turn
        let d = draw(json!({"duration": 1, "shapes": [
            {"type": "rect", "x": 0, "y": 0, "w": 1, "h": 1, "from": 0.5},
            {"type": "rect", "x": 5, "y": 0, "w": 1, "h": 1, "until": 0.5},
            {"type": "pixels", "x": 9, "y": 0, "every": 0.2, "frames": [["#"], ["."]]}
        ]})).unwrap();
        let on = |x: usize| d.frames(6, 22).iter().map(|c| lit(c).iter().any(|p| p.0 == x) as u8).collect::<Vec<_>>();
        assert_eq!(on(0), [0, 0, 0, 0, 0, 1, 1, 1, 1, 1]);
        assert_eq!(on(5), [1, 1, 1, 1, 1, 0, 0, 0, 0, 0]);
        assert_eq!(on(9), [1, 1, 0, 0, 1, 1, 0, 0, 1, 1]);
        assert_eq!(Num(vec![1.0, 2.0, 3.0]).at(0.4, Ease::Step), 2.0);
        assert_eq!(Num(vec![0.0, 10.0]).at(0.5, Ease::Smooth), 5.0);
    }

    #[test]
    fn refusals_say_what_to_do() {
        for (v, want) in [
            (json!({}), "shapes is required"),
            (json!({"shapes": []}), "shapes is required"),
            (json!({"shapes": [{"text": "A"}]}), "needs a type"),
            (json!({"shapes": [{"type": "star"}]}), "unknown type \"star\""),
            (json!({"shapes": [{"type": "text"}]}), "shapes[0] needs text"),
            (json!({"shapes": [{"type": "rect", "x": 1, "y": 1, "w": 1}]}), "needs h"),
            (json!({"shapes": [{"type": "rect", "x": "1", "y": 1, "w": 1, "h": 1}]}), "shapes[0].x must be a number"),
            (json!({"shapes": [{"type": "circle", "x": 1, "y": 1, "radius": 1}]}), "no \"radius\""),
            (json!({"shapes": [{"type": "circle", "x": 1, "y": 1, "color": "pink"}]}), "Unknown color \"pink\""),
            (json!({"shapes": [{"type": "pixels", "rows": ["x"]}]}), "unknown character \"x\""),
            (json!({"duration": 2, "shapes": [{"type": "circle", "x": 1, "y": 1, "from": 3}]}), "until must be later"),
            (json!({"duration": 61, "shapes": [{"type": "circle", "x": 1, "y": 1}]}), "duration must be a number from 0 to 60"),
        ] {
            let e = draw(v.clone()).err().unwrap_or_default();
            assert!(e.contains(want), "{v}: {e}");
        }
    }

    /// The biggest things it will accept don't take long, and still make a message.
    #[test]
    fn worst_case() {
        let s: Vec<Value> = (0..MAX_SHAPES)
            .map(|i| match i % 3 {
                0 => json!({"type": "line", "x": [-1e9, 1e9], "y": 0, "x2": 1e9, "y2": 90, "thickness": 8}),
                1 => json!({"type": "circle", "x": 100, "y": 50, "r": [0, 1e9], "color": "red"}),
                _ => json!({"type": "rect", "x": -1e9, "y": -1e9, "w": 1e9, "h": [0, 1e9]}),
            })
            .collect();
        let t = std::time::Instant::now();
        let f = draw(json!({"shapes": s, "duration": 12})).unwrap().frames(12, 40);
        assert_eq!(f.len(), 120);
        assert!(t.elapsed().as_secs() < 30, "{:?}", t.elapsed());
    }

    #[test]
    fn previews() {
        let d = draw(json!({"duration": 2, "shapes": [{"type": "text", "text": "HELLO", "x": [0, 90], "color": "green"}]})).unwrap();
        let f = d.frames(6, 22);
        let png = base64::engine::general_purpose::STANDARD.decode(preview(&f, true)).unwrap();
        assert!(png.starts_with(b"\x89PNG"));
        assert_eq!(u32::from_be_bytes(png[16..20].try_into().unwrap()), 132 * 3 * 2 + 9);
        assert!(png.len() < 20_000, "{}", png.len());
        assert_ne!(preview(&f, true), preview(&f, false));
        assert_eq!(dots_of(&d, &f).unwrap().frames.len(), 20);
        assert!(d.colored() && d.cut_off(22).is_none());
        assert_eq!(draw(json!({"shapes": [{"type": "text", "text": "FAR TOO LONG", "scale": 3}]})).unwrap().cut_off(22).as_deref(), Some("FAR TOO LONG"));
    }
}
