use super::Ear;
use crate::asr::models::{is_installed, model_path, ModelSpec, MODELS};
use crate::asr::{audio, whisper, words};
use crate::edit::captions::CaptionWord;
use crate::make::watch::Watch;
use std::path::Path;

// Small ones hear a clean voice as well as large ones do, and are quicker.
const FIRST: [&str; 4] = ["base.en", "base", "small.en", "tiny.en"];

// The speech recognition of the captions. It is only used when the person fetched it for them.
pub struct Whisper;

fn model(language: &str) -> Option<&'static ModelSpec> {
    let all = FIRST
        .iter()
        .filter_map(|id| MODELS.iter().find(|m| m.id == *id));
    let mut fit = all.filter(|m| m.multilingual || language == "en");
    fit.find(|m| is_installed(m.id))
}

impl Whisper {
    pub fn set_up() -> Option<Self> {
        let any = MODELS.iter().any(|m| is_installed(m.id));
        any.then_some(Self)
    }
}

impl Ear for Whisper {
    fn hear(&self, wav: &Path, language: &str, w: &Watch) -> Result<Vec<CaptionWord>, String> {
        let Some(model) = model(language) else {
            return Ok(Vec::new());
        };
        let of = whisper::AsrParams {
            model_path: model_path(model.id),
            language: language.into(),
            threads: whisper::default_threads(),
            vad_model: None,
        };
        let sound = audio::decode_16k_mono(wav)?;
        let heard = whisper::transcribe(&sound, &of, &|_| {}, &|| w.check().is_err());
        w.check()?;
        Ok(words::words_from_tokens(&heard?))
    }
}
