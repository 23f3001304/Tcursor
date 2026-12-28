use super::desk::{Desk, State};
use super::fetch;
use super::job::{self, Bench};
use super::watch::{Now, Watch, STOPPED};
use crate::edit::object::{Kind, Object};
use crate::session::paths::ProjectPaths;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::Emitter;

// The models: whether they are there, and how much there is to fetch.
#[derive(Serialize)]
pub struct Models {
    there: bool,
    size: String,
    // What is still missing, when some of it is there already.
    left: Option<String>,
}

static FETCHING: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);
static DESK: Mutex<Option<Arc<Desk>>> = Mutex::new(None);

fn desk() -> Arc<Desk> {
    let mut desk = DESK.lock().unwrap_or_else(|e| e.into_inner());
    desk.get_or_insert_default().clone()
}

fn models(b: &Bench) -> Models {
    let (all, left) = (fetch::whole(b.pack), fetch::missing(&b.models, b.pack));
    Models {
        there: left == 0,
        size: fetch::size(all),
        left: (left > 0 && left < all).then(|| fetch::size(left)),
    }
}

async fn aside<T: Send + 'static>(
    f: impl FnOnce(&Bench) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let work = tauri::async_runtime::spawn_blocking(move || f(&Bench::of_user()));
    work.await.map_err(|e| e.to_string())?
}

// Looks for the objects that have no shape yet. It answers at once, and `objects-now` tells how it goes on.
#[tauri::command]
pub async fn objects_find(
    app: tauri::AppHandle,
    folder: PathBuf,
    objects: Vec<Object>,
    again: Option<String>,
) -> Result<State, String> {
    let tell = move |s: State| drop(app.emit("objects-now", s));
    aside(move |b| Ok(desk().want(b.clone(), folder, objects, again, Arc::new(tell)))).await
}

#[tauri::command]
pub fn objects_stop() {
    desk().stop();
}

// Shapes that belong to no object any more go. Only when a project is opened, so that every step back still has its
// shapes.
#[tauri::command]
pub async fn objects_tidy(folder: PathBuf, objects: Vec<Object>) -> Result<(), String> {
    aside(move |_| {
        job::tidy(&ProjectPaths { folder }, &objects);
        Ok(())
    })
    .await
}

#[derive(Serialize)]
pub struct Lit {
    object: Object,
    // Its shape as a picture that is laid over the recording. A box needs none, and one that is not there has none.
    shape: Option<String>,
}

// What somebody points at.
#[tauri::command]
pub async fn object_glimpse(folder: PathBuf, object: Object, corners: bool) -> Result<Lit, String> {
    aside(move |b| {
        let paths = ProjectPaths { folder };
        let g = job::glimpse(b, &paths, &object, corners, &Watch::default())?;
        let drawn = g.object.kind != Kind::Box && g.seen();
        Ok(Lit {
            shape: drawn.then(|| g.lit()).flatten(),
            object: g.object,
        })
    })
    .await
}

#[tauri::command]
pub async fn objects_models() -> Result<Models, String> {
    aside(|b| Ok(models(b))).await
}

// INVARIANT: only the button that names the size calls this. No AI can.
#[tauri::command]
pub async fn objects_fetch(app: tauri::AppHandle) -> Result<Models, String> {
    aside(move |b| {
        let stop = Arc::new(AtomicBool::new(false));
        {
            let mut now = FETCHING.lock().unwrap_or_else(|e| e.into_inner());
            if now.is_some() {
                return Err("The models are being fetched already.".into());
            }
            *now = Some(stop.clone());
        }
        let tell = move |now: Now| drop(app.emit("objects-fetch", now));
        let got = fetch::get(&b.models, b.pack, &Watch::new(tell, stop));
        *FETCHING.lock().unwrap_or_else(|e| e.into_inner()) = None;
        got.or_else(|e| if e == STOPPED { Ok(()) } else { Err(e) })?;
        Ok(models(b))
    })
    .await
}

#[tauri::command]
pub async fn objects_remove() -> Result<Models, String> {
    aside(|b| {
        if FETCHING.lock().unwrap_or_else(|e| e.into_inner()).is_some() {
            return Err("The models are being fetched. Stop that first.".into());
        }
        b.remove_models()?;
        Ok(models(b))
    })
    .await
}

#[tauri::command]
pub fn objects_fetch_stop() {
    let now = FETCHING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(stop) = now.as_ref() {
        stop.store(true, Ordering::Relaxed);
    }
}
