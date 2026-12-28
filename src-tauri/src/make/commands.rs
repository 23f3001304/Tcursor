use super::online::Which;
use super::setup::{Bench, Change, Models, Pictures, Voices};
use super::watch::{Now, Watch};
use super::{job, Ask, What};
use crate::card::Card;
use crate::platform::secrets;
use crate::ports::secrets::Secret;
use crate::shelf::commands::{shown, Shown};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::Emitter;

#[derive(Serialize)]
pub struct Status {
    pictures: Pictures,
    models: Models,
    voices: Voices,
    // The services there is a key for. INVARIANT: never the key.
    keys: Vec<Which>,
    // Why a picture or a model cannot be made now, or nothing.
    no_picture: Option<String>,
    no_model: Option<String>,
    // What is free on the graphics card, where somebody can tell.
    card: Option<Card>,
}

type Stops = Mutex<Option<Arc<AtomicBool>>>;
static MAKING: Stops = Mutex::new(None);

fn status(b: &Bench) -> Status {
    let (choice, s) = (b.choice(), secrets());
    let keys = Which::ALL.into_iter().filter(|w| s.get(w.key()).is_some());
    Status {
        keys: keys.collect(),
        no_picture: job::ready(b, s.as_ref(), What::Picture).err(),
        no_model: job::ready(b, s.as_ref(), What::Model).err(),
        card: Card::now(),
        pictures: choice.pictures,
        models: choice.models,
        voices: choice.voices,
    }
}

async fn aside<T: Send + 'static>(
    f: impl FnOnce(&Bench) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let work = tauri::async_runtime::spawn_blocking(move || f(&Bench::of_user()));
    work.await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn make_status() -> Result<Status, String> {
    aside(|b| Ok(status(b))).await
}

#[tauri::command]
pub async fn make_choose(change: Change) -> Result<Status, String> {
    aside(move |b| {
        b.choose(change)?;
        Ok(status(b))
    })
    .await
}

// An empty key takes the stored one away.
#[tauri::command]
pub async fn make_set_key(of: Which, key: String) -> Result<Status, String> {
    let secret = Secret::new(&key);
    aside(move |b| {
        match secret {
            Some(s) => secrets().put(of.key(), &s)?,
            None => secrets().forget(of.key())?,
        }
        Ok(status(b))
    })
    .await
}

#[tauri::command]
pub async fn make_start(app: tauri::AppHandle, ask: Ask) -> Result<Shown, String> {
    aside(move |b| {
        let stop = Arc::new(AtomicBool::new(false));
        let tell = move |now: Now| drop(app.emit("make-now", now));
        // A second one is turned down by the job itself, and must not take the first one's Stop away.
        if !job::busy(b) {
            *MAKING.lock().unwrap_or_else(|e| e.into_inner()) = Some(stop.clone());
        }
        let asset = job::make(b, secrets().as_ref(), ask, &Watch::new(tell, stop))?;
        Ok(shown(&b.shelf, asset))
    })
    .await
}

#[tauri::command]
pub fn make_stop() {
    let now = MAKING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(stop) = now.as_ref() {
        stop.store(true, Ordering::Relaxed);
    }
}
