//! What the built-in clock and weather draw on a flip-dot board, in place of their characters
//! (which stay as the fallback, see `dots.rs`). The phone and TV apps draw the same, dot for
//! dot: conformance/dots/faces.json holds them to it.

use crate::dots::{clip, Canvas, Dots, LIT};
use serde::Serialize;
use std::f64::consts::PI;

const RED: u8 = 2;
const YELLOW: u8 = 4;
const BLUE: u8 = 6;
const WHITE: u8 = 8;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "art", rename_all = "camelCase")]
pub enum Art {
    /// A clock face with hour, minute and second hands, and the time and date beside it
    Analog { hour: u32, minute: u32, time: String, date: String },
    /// The time in big digits, with the seconds running round the edge of the board
    Orbit { time: String, date: String },
    /// A moving sky, the temperature, and what it's like in words
    Weather { sky: Sky, temp: String, words: String, range: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Sky {
    Clear,
    Partly,
    Cloud,
    Fog,
    Rain,
    Snow,
    Storm,
}

impl Sky {
    /// A WMO weather code's sky, as `builtins::condition` words it.
    pub fn of(code: i64) -> Sky {
        match code {
            0 | 1 => Sky::Clear,
            2 => Sky::Partly,
            45 | 48 => Sky::Fog,
            51..=67 | 80..=82 => Sky::Rain,
            71..=77 | 85 | 86 => Sky::Snow,
            95..=99 => Sky::Storm,
            _ => Sky::Cloud,
        }
    }
}

impl Art {
    pub fn draw(&self, rows: usize, cols: usize) -> Dots {
        match self {
            Art::Analog { hour, minute, time, date } => analog(rows, cols, *hour, *minute, time, date),
            Art::Orbit { time, date } => orbit(rows, cols, time, date),
            Art::Weather { sky, temp, words, range } => weather(rows, cols, *sky, temp, words, range),
        }
    }
}

/// The largest scale, up to `max`, at which `s` fits in w × h; 0 when it doesn't at all.
fn fit(s: &str, w: i32, h: i32, max: i32) -> i32 {
    (1..=max).rev().find(|&k| Canvas::text_width(s, k) <= w && 7 * k <= h).unwrap_or(0)
}

/// Lines of text, each as large as asked for if it fits, centred on `cx` and on the height.
/// Lines are dropped from the end until the rest fit.
fn stack(c: &mut Canvas, cx: i32, w: i32, h: i32, lines: &[(&str, i32, u8)]) {
    let mut out: Vec<(&str, i32, u8)> = lines.iter().map(|(s, k, col)| (*s, fit(s, w, h, *k), *col)).filter(|(s, k, _)| *k > 0 && !s.is_empty()).collect();
    let tall = |l: &[(&str, i32, u8)]| l.iter().map(|x| 7 * x.1).sum::<i32>() + 4 * (l.len() as i32 - 1);
    while out.len() > 1 && tall(&out) > h {
        out.pop();
    }
    let mut y = (c.h - tall(&out)) / 2;
    for (s, k, col) in out {
        c.text(s, cx - Canvas::text_width(s, k) / 2, y, k, col);
        y += 7 * k + 4;
    }
}

/// A point `len` from (cx, cy), `turn` of the way round from twelve o'clock.
fn polar(cx: f64, cy: f64, len: f64, turn: f64) -> (f64, f64) {
    let a = turn * 2.0 * PI;
    (cx + a.sin() * len, cy - a.cos() * len)
}

fn analog(rows: usize, cols: usize, hour: u32, minute: u32, time: &str, date: &str) -> Dots {
    let mut base = Canvas::for_board(rows, cols);
    let (w, h) = (base.w, base.h);
    let d = w.min(h) - 2;
    let r = d as f64 / 2.0 - 0.5;
    let beside = w - h >= 34;
    let cx = if beside { h as f64 / 2.0 - 0.5 } else { w as f64 / 2.0 - 0.5 };
    let cy = h as f64 / 2.0 - 0.5;
    for k in 0..60 {
        let turn = k as f64 / 60.0;
        let inner = if k % 15 == 0 { r - 3.0 } else if k % 5 == 0 { r - 1.0 } else { r };
        if k % 5 == 0 || r >= 20.0 {
            let ((x0, y0), (x1, y1)) = (polar(cx, cy, inner, turn), polar(cx, cy, r, turn));
            base.line(x0, y0, x1, y1, LIT);
        }
    }
    if beside {
        let room = w - h - 4;
        stack(&mut base, h + room / 2, room, h - 4, &[(time, 4, LIT), (date, 1, LIT)]);
    }
    let hour_turn = ((hour % 12) as f64 + minute as f64 / 60.0) / 12.0;
    let (hx, hy) = polar(cx, cy, r * 0.5, hour_turn);
    base.line(cx, cy, hx, hy, LIT);
    base.line(cx + 1.0, cy, hx + 1.0, hy, LIT);
    base.line(cx, cy + 1.0, hx, hy + 1.0, LIT);
    let (mx, my) = polar(cx, cy, r * 0.8, minute as f64 / 60.0);
    base.line(cx, cy, mx, my, LIT);
    let frames: Vec<Canvas> = (0..60)
        .map(|s| {
            let mut c = base.clone();
            let turn = s as f64 / 60.0;
            let ((x0, y0), (x1, y1)) = (polar(cx, cy, -r * 0.2, turn), polar(cx, cy, r * 0.88, turn));
            c.line(x0, y0, x1, y1, RED);
            c.disc(cx, cy, 1.0, RED);
            c
        })
        .collect();
    clip(&frames, 1.0, true, true)
}

/// The dots round the edge of a w × h board, clockwise from the middle of the top.
fn edge(w: i32, h: i32) -> Vec<(i32, i32)> {
    let mut p: Vec<(i32, i32)> = (0..w).map(|x| (x, 0)).collect();
    p.extend((1..h).map(|y| (w - 1, y)));
    p.extend((0..w - 1).rev().map(|x| (x, h - 1)));
    p.extend((1..h - 1).rev().map(|y| (0, y)));
    p.rotate_left((w / 2) as usize);
    p
}

fn orbit(rows: usize, cols: usize, time: &str, date: &str) -> Dots {
    let mut base = Canvas::for_board(rows, cols);
    let (w, h) = (base.w, base.h);
    // As large as leaves room for the date, or on a small board, without it.
    let (k, date) = if (h - 19) / 7 >= 2 { ((h - 19) / 7, date) } else { ((h - 8) / 7, "") };
    stack(&mut base, w / 2, w - 8, h - 8, &[(time, k, LIT), (date, 1, LIT)]);
    let path = edge(w, h);
    let n = path.len();
    let frames: Vec<Canvas> = (0..120)
        .map(|k| {
            let mut c = base.clone();
            let head = k * n / 120;
            for (i, (x, y)) in path.iter().enumerate() {
                // Every fifth second is marked ahead of the runner, lit behind it.
                let mark = (0..12).any(|m| m * n / 12 == i);
                if i <= head || mark {
                    c.set(*x, *y, LIT);
                }
            }
            for back in 0..4 {
                let (x, y) = path[(head + n - back) % n];
                c.disc(x as f64, y as f64, if back == 0 { 1.0 } else { 0.0 }, RED);
            }
            c
        })
        .collect();
    clip(&frames, 2.0, true, true)
}

fn cloud(c: &mut Canvas, cx: f64, cy: f64, r: f64, col: u8) {
    c.disc(cx - r * 0.9, cy + r * 0.25, r * 0.6, col);
    c.disc(cx, cy - r * 0.2, r * 0.85, col);
    c.disc(cx + r * 0.95, cy + r * 0.2, r * 0.65, col);
    let (x0, x1) = ((cx - r * 1.3).round() as i32, (cx + r * 1.4).round() as i32);
    let (y0, y1) = ((cy + r * 0.25).round() as i32, (cy + r * 0.85).round() as i32);
    c.rect(x0, y0, x1 - x0, y1 - y0, col);
}

fn sun(c: &mut Canvas, cx: f64, cy: f64, r: f64, k: usize) {
    c.disc(cx, cy, r * 0.5, YELLOW);
    for ray in 0..8 {
        // The rays breathe, every other one in turn.
        let long = (ray + k / 2) % 2 == 0;
        let turn = ray as f64 / 8.0;
        let ((x0, y0), (x1, y1)) = (polar(cx, cy, r * 0.72, turn), polar(cx, cy, if long { r } else { r * 0.86 }, turn));
        c.line(x0, y0, x1, y1, YELLOW);
    }
}

fn weather(rows: usize, cols: usize, sky: Sky, temp: &str, words: &str, range: &str) -> Dots {
    let mut base = Canvas::for_board(rows, cols);
    let (w, h) = (base.w, base.h);
    let icon = h.min(w / 2);
    let room = w - icon - 4;
    stack(&mut base, icon + room / 2, room, h - 2, &[(temp, 3, LIT), (words, 1, LIT), (range, 1, LIT)]);
    let (cx, cy, r) = (icon as f64 / 2.0, h as f64 / 2.0 - 0.5, icon as f64 / 2.0 - 2.0);
    let frames: Vec<Canvas> = (0..12)
        .map(|k| {
            let mut c = base.clone();
            // How far falling things have fallen, in twelfths of the space below the cloud.
            let fall = |lane: i32, speed: i32| (k as i32 * speed + lane * 5) % 12;
            let (top, depth) = (cy + r * 0.35, r * 0.65);
            match sky {
                Sky::Clear => sun(&mut c, cx, cy, r, k),
                Sky::Partly => {
                    sun(&mut c, cx + r * 0.3, cy - r * 0.3, r * 0.7, k);
                    // A dark edge parts the two on a board of one colour.
                    cloud(&mut c, cx - r * 0.1, cy + r * 0.3, r * 0.68, 0);
                    cloud(&mut c, cx - r * 0.1, cy + r * 0.35, r * 0.55, WHITE);
                }
                Sky::Cloud => {
                    let drift = if k < 6 { k as f64 } else { 12.0 - k as f64 };
                    cloud(&mut c, cx - r * 0.1 + drift * r * 0.03, cy, r * 0.65, WHITE);
                }
                Sky::Fog => {
                    for i in 0..5 {
                        let y = (cy - r * 0.6 + i as f64 * r * 0.3).round() as i32;
                        let shift = (k as i32 + i * 4) % 12;
                        for x in (cx - r) as i32..(cx + r) as i32 {
                            if (x + if i % 2 == 0 { shift } else { 12 - shift }) % 12 < 9 {
                                c.set(x, y, WHITE);
                            }
                        }
                    }
                }
                Sky::Rain | Sky::Storm => {
                    for lane in 0..5 {
                        let x = cx - r * 0.7 + lane as f64 * r * 0.35;
                        let y = top + fall(lane, 1) as f64 / 12.0 * depth;
                        c.line(x, y, x - 1.0, y + 2.0, BLUE);
                    }
                    if sky == Sky::Storm && (k < 2 || k == 4) {
                        c.line(cx + r * 0.2, top, cx - r * 0.15, top + depth * 0.5, YELLOW);
                        c.line(cx - r * 0.15, top + depth * 0.5, cx + r * 0.2, top + depth * 0.5, YELLOW);
                        c.line(cx + r * 0.2, top + depth * 0.5, cx - r * 0.1, top + depth, YELLOW);
                    }
                    cloud(&mut c, cx, cy - r * 0.35, r * 0.6, WHITE);
                }
                Sky::Snow => {
                    for lane in 0..5 {
                        let x = (cx - r * 0.7 + lane as f64 * r * 0.35).round() as i32 + (k as i32 / 3 + lane) % 2;
                        let y = (top + fall(lane, 1) as f64 / 12.0 * depth).round() as i32;
                        c.set(x, y, WHITE);
                    }
                    cloud(&mut c, cx, cy - r * 0.35, r * 0.6, WHITE);
                }
            }
            c
        })
        .collect();
    clip(&frames, 6.0, true, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn samples() -> Vec<(&'static str, Art)> {
        let wx = |sky| Art::Weather { sky, temp: "27°".into(), words: "Partly cloudy".into(), range: "31° / 18°".into() };
        vec![
            ("analog", Art::Analog { hour: 9, minute: 41, time: "9:41".into(), date: "Sun 18 Oct".into() }),
            ("orbit", Art::Orbit { time: "12:45".into(), date: "PM Sun 18 Oct".into() }),
            ("clear", wx(Sky::Clear)),
            ("partly", wx(Sky::Partly)),
            ("cloud", wx(Sky::Cloud)),
            ("fog", wx(Sky::Fog)),
            ("rain", wx(Sky::Rain)),
            ("snow", wx(Sky::Snow)),
            ("storm", wx(Sky::Storm)),
        ]
    }

    /// Prints a face as dots: cargo test dot_faces_print -- --nocapture
    #[test]
    fn dot_faces_print() {
        for (name, art) in samples() {
            let d = art.draw(6, 22);
            println!("{name}: {} frames, {} KB", d.frames.len(), d.frames.iter().map(String::len).sum::<usize>() / 1024);
            let dots = crate::dots::decode(&d.frames[d.frames.len() / 3], d.width * d.height).unwrap();
            for row in dots.chunks(d.width) {
                println!("{}", row.iter().map(|&c| b" #ROYGBVW"[c as usize] as char).collect::<String>());
            }
        }
    }

    #[test]
    fn every_size_draws_and_is_valid() {
        for (_, art) in samples() {
            for (rows, cols) in [(6, 22), (3, 15), (8, 30), (12, 40), (2, 8), (12, 8), (1, 1)] {
                let d = art.draw(rows, cols);
                assert_eq!(Dots::parse(&d.to_json()).unwrap(), d, "{rows}x{cols}");
            }
        }
    }

    /// conformance/dots/faces.json: every frame of every face, as a hash. RB_WRITE_VECTORS=1
    /// writes it.
    #[test]
    fn faces_vectors() {
        let mut out = vec![];
        for (name, art) in samples() {
            for (rows, cols) in [(6, 22), (3, 15), (8, 30)] {
                let d = art.draw(rows, cols);
                out.push(json!({"name": name, "face": art, "rows": rows, "cols": cols, "width": d.width, "height": d.height, "fps": d.fps, "sync": d.sync,
                    "frames": d.frames.len(), "first": d.frames[0], "hash": crate::plugins::hash(&[&d.frames.join("|")])}));
            }
        }
        crate::dots::vectors("faces.json", &Value::Array(out));
    }
}
