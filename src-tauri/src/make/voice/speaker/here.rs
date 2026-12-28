use super::{Each, Order, Speaker, Spoken, Voice};
use crate::make::engine::run::run;
use crate::make::job::alone;
use crate::make::packs;
use crate::make::setup::Bench;
use crate::make::voice::numbers::in_words;
use crate::make::watch::Watch;
use crate::packs::program;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Command;

// The same number for every sentence, so that all of them sound like the same day.
const SEED: u32 = 7;
const MOST_THREADS: usize = 8;

const SMALL: [(&str, &str, &str); 5] = [
    ("Hugh", "Man, close", "en-GB"),
    ("Bryony", "Woman, relaxed", "en-GB"),
    ("Everly", "Woman, gentle", "en-US"),
    ("Harper", "Woman, confident", "en-US"),
    ("Preston", "Man, steady", "en-US"),
];
const LARGE: [(&str, &str, &str); 9] = [
    ("Ryan", "ryan", "Man, lively"),
    ("Aiden", "aiden", "Man, bright"),
    ("Serena", "serena", "Woman, warm, best in Chinese"),
    ("Vivian", "vivian", "Woman, bright, best in Chinese"),
    ("Dylan", "dylan", "Man, young, best in Chinese"),
    ("Eric", "eric", "Man, husky, best in Chinese"),
    ("Fu", "uncle_fu", "Man, older, best in Chinese"),
    ("Anna", "ono_anna", "Woman, light, best in Japanese"),
    ("Sohee", "sohee", "Woman, warm, best in Korean"),
];
const TONGUES: [&str; 10] = ["en", "zh", "fr", "de", "it", "ja", "ko", "pt", "ru", "es"];

// Voices that audio.cpp makes on this computer: Phonon, which is small and speaks English, and Qwen3-TTS, which
// speaks ten languages and understands in words how to say something. INVARIANT: both speak on the processor.
// It is faster there (7 s against 21 s for a sentence, on a computer with 24 cores and a large card), and the
// memory of the card stays free.
pub struct Here {
    b: Bench,
    program: PathBuf,
}

impl Here {
    pub fn new(b: &Bench) -> Option<Self> {
        let folder = b.folder();
        let program = program(&folder, packs::AUDIO, "audiocpp_cli")?;
        b.has(&packs::VOICES).then(|| Self {
            b: b.clone(),
            program,
        })
    }

    fn command(&self, large: bool, asks: &Path, out: &Path) -> Command {
        let (family, model) = match large {
            true => ("qwen3_tts", packs::QWEN),
            false => ("gradium_phonon", packs::PHONON),
        };
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get() / 2);
        let mut c = Command::new(&self.program);
        c.args(["--task", "tts", "--family", family, "--model"]);
        c.arg(self.b.folder().join(model))
            .args(["--backend", "cpu"]);
        c.args(["--threads", &threads.clamp(1, MOST_THREADS).to_string()]);
        c.arg("--request-sequence").arg(asks);
        c.arg("--out-dir").arg(out).arg("--metrics");
        c
    }

    fn asks(&self, o: &Order, large: Option<&str>) -> serde_json::Value {
        let small = format!("voices/{}.safetensors", o.voice.name.to_lowercase());
        let small = self.b.folder().join(small);
        let one = |(i, line): (usize, &String)| match large {
            Some(id) => json!({
                "id": format!("s{i}"), "text": line, "seed": SEED, "voice_id": id,
                "language": super::tongue(&o.of.language), "instruct": o.of.how,
            }),
            None => json!({
                "id": format!("s{i}"), "text": in_words(line), "seed": SEED,
                "options": {"voice_embedding_file": small},
            }),
        };
        let all = o.lines.iter().enumerate().map(one);
        json!({"requests": all.collect::<Vec<_>>()})
    }
}

impl Speaker for Here {
    fn name(&self) -> &'static str {
        "This computer"
    }

    fn voices(&self) -> Result<Vec<Voice>, String> {
        let large = LARGE.iter().map(|(name, _, about)| Voice {
            name: (*name).into(),
            about: (*about).into(),
            told: true,
            ..Voice::default()
        });
        let small = SMALL.iter().map(|(name, about, language)| Voice {
            name: (*name).into(),
            about: (*about).into(),
            language: (*language).into(),
            ..Voice::default()
        });
        let large = large.filter(|_| self.b.has(&packs::EXPRESSIVE));
        Ok(large.chain(small).collect())
    }

    fn say(&self, o: &Order, w: &Watch, each: Each) -> Result<(), String> {
        let large = LARGE.iter().find(|v| v.0 == o.voice.name).map(|v| v.1);
        let tongue = super::tongue(&o.of.language);
        if large.is_some() && !tongue.is_empty() && !TONGUES.contains(&tongue.as_str()) {
            return Err(format!("{} does not speak \"{tongue}\".", o.voice.name));
        }
        let _own = large.map(|_| alone(&self.b)).transpose()?;
        let (asks, count) = (o.room.join("say.json"), o.lines.len());
        let text = self.asks(o, large).to_string();
        std::fs::write(&asks, text).map_err(|e| e.to_string())?;
        w.say("Getting the voice ready", 0.0);
        let there = |i: &usize| o.room.join(format!("s{i}.wav")).is_file();
        let c = self.command(large.is_some(), &asks, o.room);
        run(c, w, &mut |_| {
            let done = (0..count).filter(there).count();
            if done > 0 {
                w.say("Speaking", done as f32 / count as f32);
            }
        })?;
        for i in 0..count {
            let wav = std::fs::read(o.room.join(format!("s{i}.wav")));
            let wav = wav.map_err(|_| "The program ended without saying all of it.")?;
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

#[cfg(test)]
#[path = "here_tests.rs"]
mod tests;
