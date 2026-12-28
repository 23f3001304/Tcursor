use super::desk::{Desk, State};
use super::job::{self, Bench};
use super::watch::Watch;
use crate::edit::object::{Kind, Object};
use crate::session::paths::ProjectPaths;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::Emitter;

static DESK: Mutex<Option<Arc<Desk>>> = Mutex::new(None);

fn desk() -> Arc<Desk> {
    let mut desk = DESK.lock().unwrap_or_else(|e| e.into_inner());
    desk.get_or_insert_default().clone()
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
