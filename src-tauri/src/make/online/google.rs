use super::send::{json, packed, unpacked, words, Bad, Body, Call};
use super::Which;
use crate::make::engine::{Engine, Order};
use crate::make::watch::Watch;
use crate::ports::secrets::Secret;
use serde_json::{json, Value};

pub const HOST: &str = "https://generativelanguage.googleapis.com";
const MODEL: &str = "gemini-nano-banana-3";
// The way requests look is fixed by this day.
pub const SINCE: &str = "2026-05-20";
const SHAPES: [(&str, f32); 10] = [
    ("1:1", 1.0),
    ("2:3", 2.0 / 3.0),
    ("3:2", 1.5),
    ("3:4", 0.75),
    ("4:3", 4.0 / 3.0),
    ("4:5", 0.8),
    ("5:4", 1.25),
    ("9:16", 9.0 / 16.0),
    ("16:9", 16.0 / 9.0),
    ("21:9", 21.0 / 9.0),
];
// Up to so many pixels the small size is sharp enough.
const SMALL: u32 = 1_200_000;

pub struct Google {
    pub(super) host: String,
    key: Secret,
}

impl Google {
    pub fn new(key: Secret) -> Self {
        let host = HOST.into();
        Self { host, key }
    }
}

pub fn bad(status: u16, body: &Value) -> Bad {
    let code = body["error"]["code"].as_str().unwrap_or_default();
    let said = body["error"]["message"].as_str().unwrap_or_default();
    match (status, code) {
        (_, c) if c.starts_with("image_") || c == "no_image" => Bad::Refused,
        (_, "quota_exceeded") => Bad::Money,
        (401 | 403, _) => Bad::Key,
        (400, _) if said.contains("API key") => Bad::Key,
        (402, _) => Bad::Money,
        (429 | 503, _) => Bad::Busy,
        _ => Bad::Other,
    }
}

pub(super) fn shape([w, h]: [u32; 2]) -> &'static str {
    let own = (w as f32 / h as f32).ln();
    let off = |(_, k): &(&str, f32)| (k.ln() - own).abs();
    let near = SHAPES.iter().min_by(|a, b| off(a).total_cmp(&off(b)));
    near.map_or("1:1", |(name, _)| name)
}

impl Engine for Google {
    fn name(&self) -> &'static str {
        "Google Nano Banana 3"
    }

    fn clears(&self) -> bool {
        true
    }

    fn seeded(&self) -> bool {
        false
    }

    fn make(&self, o: &Order, w: &Watch) -> Result<Vec<u8>, String> {
        let mut input = vec![json!({"type": "text", "text": o.text})];
        input.extend(
            o.like
                .iter()
                .map(|png| json!({"type": "image", "mime_type": "image/png", "data": packed(png)})),
        );
        let large = o.size[0] * o.size[1] > SMALL;
        let mut format = json!({
            "type": "image",
            "mime_type": "image/png",
            "aspect_ratio": shape(o.size),
            "image_size": if large { "2K" } else { "1K" },
        });
        if o.clear {
            format["background"] = "transparent".into();
        }
        let call = Call {
            url: format!("{}/v1beta/interactions", self.host),
            key: Some(("x-goog-api-key", self.key.clone())),
            more: vec![("Api-Revision", SINCE)],
            // Nothing of it is to be kept over there.
            body: Body::Json(json!({
                "model": MODEL, "store": false, "input": input, "response_format": format
            })),
        };
        w.say("Google is painting", 0.1);
        let answer = json(Which::Google, &call, bad, w)?;
        let steps = answer["steps"].as_array().into_iter().flatten();
        let parts = steps
            .filter(|s| s["type"] == "model_output")
            .flat_map(|s| s["content"].as_array().into_iter().flatten());
        let image = parts.filter(|p| p["type"] == "image").next_back();
        match image {
            Some(p) => unpacked(Which::Google, p["data"].as_str()),
            // It answered in words only, which is how it says no.
            None => Err(words(Which::Google, Bad::Refused, "")),
        }
    }
}
