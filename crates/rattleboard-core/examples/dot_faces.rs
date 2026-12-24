//! Writes the built-in dot faces as JSON, to look at them: cargo run --example dot_faces > faces.json
use rattleboard_core::dot_faces::{Art, Sky};
use serde_json::{json, Map};

fn main() {
    let mut out = Map::new();
    let wx = |sky| Art::Weather { sky, temp: "27°".into(), words: "Partly cloudy".into(), range: "31° / 18°".into() };
    out.insert("analog".into(), json!(Art::Analog { hour: 9, minute: 41, time: "9:41".into(), date: "Sun 18 Oct".into() }.draw(6, 22)));
    out.insert("orbit".into(), json!(Art::Orbit { time: "12:45".into(), date: "PM Sun 18 Oct".into() }.draw(6, 22)));
    for (k, s) in [("clear", Sky::Clear), ("partly", Sky::Partly), ("cloud", Sky::Cloud), ("fog", Sky::Fog), ("rain", Sky::Rain), ("snow", Sky::Snow), ("storm", Sky::Storm)] {
        out.insert(k.into(), json!(wx(s).draw(6, 22)));
    }
    println!("{}", serde_json::Value::Object(out));
}
