use super::{Each, Order, Speaker, Spoken, Voice};
use crate::make::online::google::{bad, HOST, SINCE};
use crate::make::online::send::{json, unpacked, words, Bad, Body, Call};
use crate::make::online::Which;
use crate::make::watch::Watch;
use crate::ports::secrets::Secret;
use serde_json::json;

const MODEL: &str = "gemini-3.8-flash-tts";
const VOICES: [(&str, &str); 6] = [
    ("Charon", "Man, clear"),
    ("Sulafat", "Woman, warm"),
    ("Algieba", "Man, smooth"),
    ("Kore", "Woman, firm"),
    ("Aoede", "Woman, light"),
    ("Puck", "Man, lively"),
];

// The voices of Google. They speak every language they are given, and do not say when they say what.
pub struct Google {
    pub(super) host: String,
    key: Secret,
}

impl Google {
    pub fn new(key: Secret) -> Self {
        let host = HOST.into();
        Self { host, key }
    }

    fn one(&self, line: &str, o: &Order, w: &Watch) -> Result<Vec<u8>, String> {
        let mut text = json!({"type": "text", "text": line});
        if !o.of.how.is_empty() {
            text["annotations"] = json!([{"type": "speech_metadata", "style": o.of.how}]);
        }
        let call = Call {
            url: format!("{}/v1beta/interactions", self.host),
            key: Some(("x-goog-api-key", self.key.clone())),
            more: vec![("Api-Revision", SINCE)],
            // Nothing of it is to be kept over there.
            body: Body::Json(json!({
                "model": MODEL, "store": false,
                "input": [{"type": "user_input", "content": [text]}],
                "response_format": {"type": "audio"},
                "generation_config": {"speech_config": [{"voice": o.voice.name}]},
            })),
        };
        let answer = json(Which::Google, &call, bad, w)?;
        let steps = answer["steps"].as_array().into_iter().flatten();
        let parts = steps.flat_map(|s| s["content"].as_array().into_iter().flatten());
        match parts.filter(|p| p["type"] == "audio").next_back() {
            Some(p) => unpacked(Which::Google, p["data"].as_str()),
            None => Err(words(Which::Google, Bad::Refused, "")),
        }
    }
}

impl Speaker for Google {
    fn name(&self) -> &'static str {
        "Google"
    }

    fn voices(&self) -> Result<Vec<Voice>, String> {
        let all = VOICES.iter().map(|(name, about)| Voice {
            name: (*name).into(),
            about: (*about).into(),
            told: true,
            ..Voice::default()
        });
        Ok(all.collect())
    }

    fn say(&self, o: &Order, w: &Watch, each: Each) -> Result<(), String> {
        for (i, line) in o.lines.iter().enumerate() {
            w.say("Google is speaking", i as f32 / o.lines.len() as f32);
            let wav = self.one(line, o, w)?;
            each(
                i,
                Spoken {
                    wav,
                    marks: Vec::new(),
                },
            )?;
        }
        Ok(())
    }
}
