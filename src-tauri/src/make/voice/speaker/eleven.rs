use super::{tongue, Each, Order, Speaker, Spoken, Voice};
use crate::make::online::send::{json, unpacked, Bad, Body, Call};
use crate::make::online::Which;
use crate::make::watch::Watch;
use crate::ports::secrets::Secret;
use serde_json::{json, Value};

const HOST: &str = "https://api.elevenlabs.io";
const MODEL: &str = "eleven_v4";

// The voices of ElevenLabs. They say when they say each letter.
pub struct Eleven {
    pub(super) host: String,
    key: Secret,
}

fn bad(status: u16, body: &Value) -> Bad {
    match (status, body["detail"]["status"].as_str()) {
        (_, Some("quota_exceeded")) | (402, _) => Bad::Money,
        (401 | 403, _) => Bad::Key,
        (429 | 503, _) => Bad::Busy,
        _ => Bad::Other,
    }
}

impl Eleven {
    pub fn new(key: Secret) -> Self {
        let host = HOST.into();
        Self { host, key }
    }

    fn call(&self, path: &str, body: Body, w: &Watch) -> Result<Value, String> {
        let call = Call {
            url: format!("{}{path}", self.host),
            key: Some(("xi-api-key", self.key.clone())),
            more: Vec::new(),
            body,
        };
        json(Which::Elevenlabs, &call, bad, w)
    }

    fn one(&self, line: &str, o: &Order, w: &Watch) -> Result<Spoken, String> {
        // How it is said stands in brackets before the text, and is not heard.
        let how = match o.of.how.replace(['[', ']'], "") {
            how if how.is_empty() => how,
            how => format!("[{how}] "),
        };
        let mut body = json!({"text": format!("{how}{line}"), "model_id": MODEL});
        if !o.of.language.is_empty() {
            body["language_code"] = tongue(&o.of.language).into();
        }
        let id = &o.voice.id;
        let path = format!("/v1/text-to-speech/{id}/with-timestamps?output_format=wav_24000");
        let answer = self.call(&path, Body::Json(body), w)?;
        let starts = answer["alignment"]["character_start_times_seconds"].as_array();
        let starts = starts.into_iter().flatten().filter_map(Value::as_f64);
        let before = how.chars().count();
        let ms = |s: f64| (s.max(0.0) * 1000.0).round() as u32;
        let marks = starts.enumerate().skip(before);
        Ok(Spoken {
            wav: unpacked(Which::Elevenlabs, answer["audio_base64"].as_str())?,
            marks: marks.map(|(i, s)| (i - before, ms(s))).collect(),
        })
    }
}

fn voice(v: &Value) -> Option<Voice> {
    let label = |name: &str| v["labels"][name].as_str().unwrap_or_default();
    let mut about = [label("gender"), label("descriptive"), label("accent")]
        .into_iter()
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
        .replace('_', " ");
    if let Some(first) = about.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    // A copy of somebody's voice is never offered.
    (v["category"] != "cloned").then_some(())?;
    Some(Voice {
        name: v["name"].as_str()?.trim().into(),
        id: v["voice_id"].as_str()?.into(),
        about,
        told: true,
        ..Voice::default()
    })
}

impl Speaker for Eleven {
    fn name(&self) -> &'static str {
        "ElevenLabs"
    }

    // The voices of the account the key belongs to.
    fn voices(&self) -> Result<Vec<Voice>, String> {
        let all = self.call("/v2/voices?page_size=100", Body::None, &Watch::default())?;
        let all = all["voices"].as_array().into_iter().flatten();
        let all: Vec<Voice> = all.filter_map(voice).collect();
        match all.is_empty() {
            true => Err("There is no voice in your ElevenLabs account yet. Add one there.".into()),
            false => Ok(all),
        }
    }

    fn say(&self, o: &Order, w: &Watch, each: Each) -> Result<(), String> {
        for (i, line) in o.lines.iter().enumerate() {
            w.say("ElevenLabs is speaking", i as f32 / o.lines.len() as f32);
            each(i, self.one(line, o, w)?)?;
        }
        Ok(())
    }
}
