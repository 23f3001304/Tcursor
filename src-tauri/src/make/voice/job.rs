use super::keep::{self, Kept, Piece, Told};
use super::speaker::{self, Order, Speaker, Spoken, Voice};
use super::times::{self, Levels};
use super::{ready, text, Ear};
use crate::edit::captions::CaptionWord;
use crate::edit::speech::{Say, Speech};
use crate::make::watch::Watch;
use std::path::Path;

// Between two sentences, at the usual pace, in ms.
const BREATH: f32 = 340.0;
// After one that trails off, and before what it announced.
const LONG_BREATH: f32 = 600.0;
// Between two sentences that speech recognition listens to in one go, so that it hears where each begins.
const APART: u32 = 700;

pub struct Job<'a> {
    pub speaker: Box<dyn Speaker>,
    pub voice: Voice,
    pub of: Say,
    pub kept: Kept,
    pub ear: Option<&'a dyn Ear>,
    pub w: &'a Watch,
    pub room: &'a Path,
}

fn breath(line: &str) -> f32 {
    match line.ends_with([':', '\u{2026}']) || line.ends_with("...") {
        true => LONG_BREATH,
        false => BREATH,
    }
}

impl Job<'_> {
    // INVARIANT: only what this voice listens to is in the name. One that does not understand "calm" says the same
    // with and without it, and would only say it twice.
    fn name(&self, line: &str) -> String {
        let how = if self.speaker.told() {
            &self.of.how
        } else {
            ""
        };
        let pace = format!("{:.3}", self.of.pace);
        let (who, tongue) = (&self.voice.name, &self.of.language);
        keep::name(&[self.speaker.name(), who, tongue, how, &pace, line])
    }

    // The language that is spoken: "en" of "en-US", and English when nobody says.
    fn tongue(&self) -> String {
        let all = [&self.of.language, &self.voice.language];
        let own = all.into_iter().find(|l| !l.is_empty());
        own.map_or("en".into(), |l| speaker::tongue(l))
    }

    fn say(&self, missing: &[String]) -> Result<(), String> {
        let order = Order {
            lines: missing,
            voice: &self.voice,
            of: &self.of,
            room: self.room,
        };
        let all = self.speaker.say(&order, &self.w.within(0.0, 0.85))?;
        if all.len() != missing.len() {
            return Err(format!("{} did not say all of it.", self.speaker.name()));
        }
        let mut both = missing.iter().zip(all);
        both.try_for_each(|(line, said)| self.keep(line, said))
    }

    fn keep(&self, line: &str, said: Spoken) -> Result<(), String> {
        let after = match self.speaker.paced() {
            true => 1.0,
            false => self.of.pace,
        };
        let (x, cut) = ready::trimmed(&ready::read(&said.wav, after)?);
        let (words, sound) = (text::tokens(line), Levels::of(&x));
        let marks = said.marks.iter();
        let marks = marks.map(|(at, ms)| (*at, ((*ms as f32 / after) as u32).saturating_sub(cut)));
        let marks: Vec<(usize, u32)> = marks.collect();
        let (told, known) = match marks.is_empty() {
            true => (Told::Sound, times::phrases(&words, &sound)),
            false => (Told::Voice, times::marked(&words, &marks)),
        };
        let name = self.name(line);
        ready::write(&x, &self.kept.sound(&name))?;
        let piece = Piece {
            ms: ready::ms(x.len()),
            told,
            words: times::filled(&words, &known, &sound),
        };
        self.kept.put(&name, &piece)
    }

    // Lets speech recognition listen to every sentence whose words are only guessed, to all of them in one go:
    // getting ready takes it longer than listening.
    fn listen(&self, lines: &[String], ear: &dyn Ear) -> Result<(), String> {
        let mut all: Vec<f32> = Vec::new();
        let mut guessed = Vec::new();
        for line in lines {
            let name = self.name(line);
            let Some(piece) = self.kept.get(&name).filter(|p| p.told == Told::Sound) else {
                continue;
            };
            let x = ready::kept(&self.kept.sound(&name))?;
            let (from, sound) = (ready::ms(all.len()), Levels::of(&x));
            all.extend(x);
            all.extend(vec![0.0; ready::samples(APART)]);
            guessed.push((line, name, piece, from, sound));
        }
        if guessed.is_empty() {
            return Ok(());
        }
        self.w.say("Finding the words", 0.88);
        let wav = self.room.join("listen.wav");
        ready::write(&all, &wav)?;
        let heard = ear.hear(&wav, &self.tongue(), self.w)?;
        for (line, name, mut piece, from, sound) in guessed {
            let within = from.saturating_sub(APART / 2)..from + piece.ms;
            let own = heard.iter().filter(|w| within.contains(&w.start_ms));
            let own = own.map(|w| CaptionWord {
                start_ms: w.start_ms.saturating_sub(from),
                ..w.clone()
            });
            let words = text::tokens(line);
            let known = times::matched(&words, &own.collect::<Vec<_>>());
            if known.iter().any(Option::is_some) {
                piece.words = times::filled(&words, &known, &sound);
                piece.told = Told::Heard;
                self.kept.put(&name, &piece)?;
            }
        }
        Ok(())
    }

    // All sentences one after another in one file, as loud as every narration.
    fn joined(&self, lines: &[String]) -> Result<Speech, String> {
        let names: Vec<String> = lines.iter().map(|l| self.name(l)).collect();
        let all: Vec<&str> = names.iter().map(String::as_str).collect();
        let file = format!("voice_{}.wav", keep::name(&all));
        let gone = || "What was said is not there any more. Say it again.".to_string();
        let (mut from, mut words, mut starts) = (0, Vec::new(), Vec::new());
        let mut guessed = false;
        for (line, name) in lines.iter().zip(&names) {
            let piece = self.kept.get(name).ok_or_else(gone)?;
            starts.push(from);
            guessed |= piece.told == Told::Sound;
            words.extend(piece.words.into_iter().map(|w| CaptionWord {
                start_ms: w.start_ms + from,
                end_ms: w.end_ms + from,
                text: w.text,
            }));
            from += piece.ms + (breath(line) / self.of.pace) as u32;
        }
        let last = lines
            .last()
            .map_or(0, |l| (breath(l) / self.of.pace) as u32);
        let ms = from - last;
        let to = self.kept.0.join(&file);
        if !to.is_file() {
            let mut x = vec![0.0; ready::samples(ms)];
            for (name, at) in names.iter().zip(starts) {
                let own = ready::kept(&self.kept.sound(name))?;
                for (to, v) in x[ready::samples(at)..].iter_mut().zip(own) {
                    *to += v;
                }
            }
            ready::write(&ready::levelled(x), &to)?;
        }
        Ok(Speech {
            of: Say {
                voice: self.voice.name.clone(),
                ..self.of.clone()
            },
            file,
            ms,
            part: None,
            words,
            guessed,
        })
    }

    pub fn run(&self) -> Result<Speech, String> {
        let lines = text::sentences(&self.of.say);
        let mut missing: Vec<String> = Vec::new();
        for line in &lines {
            if self.kept.get(&self.name(line)).is_none() && !missing.contains(line) {
                missing.push(line.clone());
            }
        }
        if !missing.is_empty() {
            self.say(&missing)?;
        }
        if let Some(ear) = self.ear {
            self.listen(&lines, ear)?;
        }
        self.w.check()?;
        self.w.say("Putting it together", 0.96);
        self.joined(&lines)
    }
}

#[cfg(test)]
#[path = "job_tests.rs"]
mod tests;
