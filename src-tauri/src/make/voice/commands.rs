use super::ear::Whisper;
use super::speaker::{self, Voice};
use super::{keep, speak, Ear};
use crate::edit::speech::{Say, Speech};
use crate::make::setup::Bench;
use crate::make::watch::{Now, Watch};
use crate::platform::secrets;
use serde::Serialize;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::Emitter;

static SPEAKING: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);

// Who can speak now, for the page where something is said.
#[derive(Serialize)]
pub struct Speakers {
    by: &'static str,
    voices: Vec<Voice>,
    // The one that speaks when no other is picked.
    usual: String,
    // Whether it understands in words how something is to be said.
    told: bool,
}

async fn aside<T: Send + 'static>(
    f: impl FnOnce(&Bench) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let work = tauri::async_runtime::spawn_blocking(move || f(&Bench::of_user()));
    work.await.map_err(|e| e.to_string())?
}

fn say(b: &Bench, of: Say, w: &Watch) -> Result<Speech, String> {
    let ear = Whisper::set_up();
    let ear = ear.as_ref().map(|e| e as &dyn Ear);
    speak(b, secrets().as_ref(), ear, of, w)
}

#[tauri::command]
pub async fn voice_list() -> Result<Speakers, String> {
    aside(|b| {
        let by = speaker::pick(b, secrets().as_ref())?;
        let voices = by.voices()?;
        let usual = speaker::voice(&voices, &Say::default(), &b.choice().voice)?;
        Ok(Speakers {
            by: by.name(),
            usual: usual.name,
            told: by.told(),
            voices,
        })
    })
    .await
}

// Says it and puts the sound into the project. The block is made by the edit that follows.
#[tauri::command]
pub async fn voice_say(app: tauri::AppHandle, folder: String, of: Say) -> Result<Speech, String> {
    aside(move |b| {
        let stop = Arc::new(AtomicBool::new(false));
        {
            let mut now = SPEAKING.lock().unwrap_or_else(|e| e.into_inner());
            if now.is_some() {
                return Err("Something is being said already. Wait until it is done.".into());
            }
            *now = Some(stop.clone());
        }
        let tell = move |now: Now| drop(app.emit("voice-now", now));
        let said = say(b, of, &Watch::new(tell, stop));
        *SPEAKING.lock().unwrap_or_else(|e| e.into_inner()) = None;
        let said = said?;
        keep::bring(Path::new(&folder), [said.file.as_str()].into_iter());
        Ok(said)
    })
    .await
}

#[tauri::command]
pub fn voice_stop() {
    let now = SPEAKING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(stop) = now.as_ref() {
        stop.store(true, Ordering::Relaxed);
    }
}

fn sample(language: &str) -> &'static str {
    match speaker::tongue(language).as_str() {
        "de" => "Hallo. So klinge ich, wenn ich etwas erkl\u{e4}re.",
        "fr" => "Bonjour. Voici ma voix quand j'explique quelque chose.",
        "es" => "Hola. As\u{ed} sueno cuando explico algo.",
        "it" => "Ciao. Questa \u{e8} la mia voce quando spiego qualcosa.",
        "pt" => "Ol\u{e1}. \u{c9} assim que eu falo quando explico algo.",
        _ => "Hello. This is how I sound when I explain something.",
    }
}

// How a voice sounds. It is said once and kept.
#[tauri::command]
pub async fn voice_sample(voice: String) -> Result<tauri::ipc::Response, String> {
    aside(move |b| {
        let all = speaker::pick(b, secrets().as_ref())?.voices()?;
        let of = Say {
            voice,
            ..Say::default()
        };
        let own = speaker::voice(&all, &of, "")?;
        let of = Say {
            say: sample(&own.language).into(),
            ..of
        };
        let said = speak(b, secrets().as_ref(), None, of, &Watch::default())?;
        let file = std::fs::read(b.voices().join(said.file)).map_err(|e| e.to_string())?;
        Ok(tauri::ipc::Response::new(file))
    })
    .await
}
