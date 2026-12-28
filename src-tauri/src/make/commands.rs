use super::fetch::{self, Pack};
use super::online::Which;
use super::setup::{Bench, Change, Models, Pictures, Voices};
use super::watch::{Now, Watch};
use super::{job, Ask, What};
use crate::card::Card;
use crate::platform::secrets;
use crate::ports::secrets::Secret;
use crate::shelf::commands::{shown, Shown};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::Emitter;

// What can be fetched for this computer, and how much of it is still missing.
#[derive(Serialize)]
pub struct Line {
    key: &'static str,
    size: String,
    // Empty when all of it is there.
    left: String,
    // Whether some of it is there, so that there is something to go on with or to remove.
    begun: bool,
    busy: bool,
}

#[derive(Serialize)]
pub struct Status {
    pictures: Pictures,
    models: Models,
    voices: Voices,
    folder: PathBuf,
    // The services there is a key for. INVARIANT: never the key.
    keys: Vec<Which>,
    packs: Vec<Line>,
    // Why a picture or a model cannot be made now, or nothing.
    no_picture: Option<String>,
    no_model: Option<String>,
    // What is free on the graphics card, where somebody can tell.
    card: Option<Card>,
}

type Stops = Mutex<Option<Arc<AtomicBool>>>;
static MAKING: Stops = Mutex::new(None);
static FETCHING: Mutex<Option<(&'static str, Arc<AtomicBool>)>> = Mutex::new(None);

fn status(b: &Bench) -> Status {
    let (choice, folder, s) = (b.choice(), b.folder(), secrets());
    let busy = FETCHING.lock().unwrap_or_else(|e| e.into_inner());
    let busy = busy.as_ref().map(|(key, _)| *key);
    let line = |p: &Pack| {
        let (all, left) = (fetch::whole(p), fetch::missing(&folder, p));
        Line {
            key: p.key,
            size: fetch::size(all),
            left: if left > 0 {
                fetch::size(left)
            } else {
                String::new()
            },
            begun: left < all,
            busy: busy == Some(p.key),
        }
    };
    let keys = Which::ALL.into_iter().filter(|w| s.get(w.key()).is_some());
    Status {
        keys: keys.collect(),
        packs: fetch::ALL.into_iter().map(line).collect(),
        no_picture: job::ready(b, s.as_ref(), What::Picture).err(),
        no_model: job::ready(b, s.as_ref(), What::Model).err(),
        card: Card::now(),
        pictures: choice.pictures,
        models: choice.models,
        voices: choice.voices,
        folder,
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
        let begun = |p: &Pack| fetch::missing(&b.folder(), p) < fetch::whole(p);
        if change.folder.is_some() && fetch::ALL.into_iter().any(begun) {
            return Err("Remove what is there first. Then pick another folder.".into());
        }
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

// Neither fetching nor making, so that the files can be moved or taken away.
fn resting(b: &Bench) -> Result<(), String> {
    let fetching = FETCHING.lock().unwrap_or_else(|e| e.into_inner());
    match fetching.is_some() || job::busy(b) {
        true => Err("Wait until it is done, or stop it first.".into()),
        false => Ok(()),
    }
}

fn pack(key: &str) -> Result<&'static Pack, String> {
    fetch::named(key).ok_or_else(|| format!("There is nothing called \"{key}\" to fetch."))
}

// INVARIANT: only the button that names the size calls this. No AI can.
#[tauri::command]
pub async fn make_fetch(app: tauri::AppHandle, key: String) -> Result<Status, String> {
    let pack = pack(&key)?;
    aside(move |b| {
        let stop = Arc::new(AtomicBool::new(false));
        {
            let mut now = FETCHING.lock().unwrap_or_else(|e| e.into_inner());
            if now.is_some() {
                return Err("Something is being fetched already.".into());
            }
            *now = Some((pack.key, stop.clone()));
        }
        let tell = move |now: Now| drop(app.emit("make-fetch", now));
        let got = fetch::get(&b.folder(), pack, &Watch::new(tell, stop));
        *FETCHING.lock().unwrap_or_else(|e| e.into_inner()) = None;
        got.or_else(|e| if fetch::stopped(&e) { Ok(()) } else { Err(e) })?;
        Ok(status(b))
    })
    .await
}

#[tauri::command]
pub fn make_fetch_stop() {
    let now = FETCHING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, stop)) = now.as_ref() {
        stop.store(true, Ordering::Relaxed);
    }
}

#[tauri::command]
pub async fn make_remove(key: String) -> Result<Status, String> {
    let pack = pack(&key)?;
    aside(move |b| {
        resting(b)?;
        fetch::remove(&b.folder(), pack)?;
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
