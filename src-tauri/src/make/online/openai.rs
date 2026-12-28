use super::send::{json, packed, unpacked, Bad, Body, Call};
use super::Which;
use crate::make::engine::{Engine, Order};
use crate::make::watch::Watch;
use crate::ports::secrets::Secret;
use serde_json::{json, Value};

const HOST: &str = "https://api.openai.com";
const MODEL: &str = "gpt-image-2.6-sunburst";

pub struct Openai {
    pub(super) host: String,
    key: Secret,
}

impl Openai {
    pub fn new(key: Secret) -> Self {
        let host = HOST.into();
        Self { host, key }
    }
}

fn bad(status: u16, body: &Value) -> Bad {
    let code = body["error"]["code"].as_str().unwrap_or_default();
    match (status, code) {
        (_, "moderation_blocked" | "content_policy_violation") => Bad::Refused,
        (_, "insufficient_quota" | "billing_hard_limit_reached") => Bad::Money,
        (401 | 403, _) => Bad::Key,
        (402, _) => Bad::Money,
        (429 | 503, _) => Bad::Busy,
        _ => Bad::Other,
    }
}

impl Engine for Openai {
    fn name(&self) -> &'static str {
        "OpenAI GPT Image 2.6"
    }

    fn clears(&self) -> bool {
        true
    }

    fn seeded(&self) -> bool {
        false
    }

    fn make(&self, o: &Order, w: &Watch) -> Result<Vec<u8>, String> {
        let mut body = json!({
            "model": MODEL,
            "prompt": o.text,
            "size": format!("{}x{}", o.size[0], o.size[1]),
            "quality": "medium",
            "background": if o.clear { "transparent" } else { "opaque" },
            "output_format": "png",
        });
        let mut way = "generations";
        if !o.like.is_empty() {
            way = "edits";
            let data = |png: &Vec<u8>| format!("data:image/png;base64,{}", packed(png));
            let all = o.like.iter().map(|png| json!({"image_url": data(png)}));
            body["images"] = all.collect();
        }
        let call = Call {
            url: format!("{}/v1/images/{way}", self.host),
            key: Some(("Authorization", self.key.clone())),
            more: vec![],
            body: Body::Json(body),
        };
        w.say("OpenAI is painting", 0.1);
        let answer = json(Which::Openai, &call, bad, w)?;
        unpacked(Which::Openai, answer["data"][0]["b64_json"].as_str())
    }
}
