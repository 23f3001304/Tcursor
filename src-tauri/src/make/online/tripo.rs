use super::send::{json, said, send, words, Bad, Body, Call};
use super::Which;
use crate::make::engine::{Engine, Order};
use crate::make::watch::Watch;
use crate::ports::secrets::Secret;
use serde_json::{json, Value};
use std::time::Duration;

const HOST: &str = "https://openapi.tripo3d.ai/v3";
const MODEL: &str = "v3.5-20261108";
// Enough for a thing that is seen in a film, and quick to draw.
const FACES: u32 = 100_000;

pub struct Tripo {
    pub(super) host: String,
    // How often it is asked whether it is done.
    pub(super) pace: Duration,
    key: Secret,
}

fn bad(status: u16, body: &Value) -> Bad {
    match (status, body["code"].as_i64().unwrap_or(0)) {
        (_, 2 | 1002) | (401, _) => Bad::Key,
        (_, 2010) | (402, _) => Bad::Money,
        (_, 2008) => Bad::Refused,
        (_, 1007 | 2000) | (429 | 503, _) => Bad::Busy,
        _ => Bad::Other,
    }
}

impl Tripo {
    pub fn new(key: Secret) -> Self {
        let host = HOST.into();
        let pace = Duration::from_secs(2);
        Self { host, pace, key }
    }

    fn ask(&self, way: &str, body: Body, w: &Watch) -> Result<Value, String> {
        let call = Call {
            url: format!("{}/{way}", self.host),
            key: Some(("Authorization", self.key.clone())),
            more: vec![],
            body,
        };
        let mut answer = json(Which::Tripo, &call, bad, w)?;
        match answer["code"].as_i64() {
            Some(0) => Ok(answer["data"].take()),
            _ => Err(words(Which::Tripo, bad(200, &answer), said(&answer))),
        }
    }
}

fn name(v: &Value) -> Result<&str, String> {
    v.as_str()
        .ok_or_else(|| words(Which::Tripo, Bad::Other, ""))
}

impl Engine for Tripo {
    fn name(&self) -> &'static str {
        "Tripo 3.5"
    }

    fn seeded(&self) -> bool {
        false
    }

    fn make(&self, o: &Order, w: &Watch) -> Result<Vec<u8>, String> {
        let png = o.like.first().ok_or("A 3D model needs a picture.")?;
        w.say("Sending the picture to Tripo", 0.0);
        let file = self.ask("files", Body::Png(png.clone()), w)?;
        let order = json!({
            "input": name(&file["file_token"])?, "model": MODEL,
            "texture": true, "pbr": true, "face_limit": FACES
        });
        let task = self.ask("generation/image-to-model", Body::Json(order), w)?;
        let way = format!("tasks/{}", name(&task["task_id"])?);
        let url = loop {
            let now = self.ask(&way, Body::None, w)?;
            match now["status"].as_str().unwrap_or_default() {
                "success" => break name(&now["output"]["model_url"])?.to_string(),
                "queued" | "running" => {
                    let part = now["progress"].as_f64().unwrap_or(0.0) as f32 / 100.0;
                    w.say("Tripo is making the model", 0.05 + part * 0.9);
                }
                "banned" => return Err(words(Which::Tripo, Bad::Refused, "")),
                _ => {
                    let why = now["error_message"].as_str().unwrap_or_default();
                    return Err(words(Which::Tripo, Bad::Other, why));
                }
            }
            w.rest(self.pace)?;
        };
        w.say("Fetching the model", 0.95);
        // The file lies somewhere else, and that place must not see the key.
        let file = Call {
            url,
            key: None,
            more: vec![],
            body: Body::None,
        };
        send(Which::Tripo, &file, bad, w)
    }
}
