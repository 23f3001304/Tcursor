use super::browser::Browser;
use super::desktop;
use super::eyes::pack;
use super::job;
use super::run::{Now, Stop, Watch};
use super::steps::{Shot, Site, Step, WINDOW};
use crate::platform::Platform;
use crate::session::record::emit::TakeHooks;
use crate::session::record::recorder::Recorder;
use serde::Serialize;
use serde_json::json;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use tauri::{AppHandle, Emitter, Manager, State};

const RECORDING: &str = "A recording is running. Stop it first.";

// One demo at a time.
static RUNNING: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);
// The window in which the person signs in or does what TCursor never does.
static OPEN: Mutex<Option<Browser>> = Mutex::new(None);

fn held<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn begin(app: AppHandle) -> Watch {
    let stop = Arc::new(AtomicBool::new(false));
    if let Some(old) = held(&RUNNING).replace(stop.clone()) {
        old.store(true, Ordering::Relaxed);
    }
    let tell = move |now: Now| {
        let _ = app.emit("demo-now", now);
    };
    Watch::new(tell, stop)
}

async fn aside<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, Stop> + Send + 'static,
) -> Result<T, Stop> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .unwrap_or_else(|_| Err("Something went wrong inside TCursor.".to_string().into()))
}

#[derive(Serialize)]
pub struct Ready {
    // Whether the local model is there. Without it the person writes the steps.
    eyes: bool,
    // Whether the person has TCursor's browser open.
    open: bool,
}

#[tauri::command(async)]
pub fn demo_ready() -> Ready {
    Ready {
        eyes: pack::installed(&crate::packs::folder()).is_some(),
        open: held(&OPEN).is_some(),
    }
}

fn window(at: &str) -> bool {
    at.starts_with(WINDOW)
}

#[tauri::command]
pub async fn demo_plan(
    app: AppHandle,
    at: String,
    show: String,
    tall: bool,
) -> Result<Vec<Step>, Stop> {
    let platform = app.state::<Arc<Platform>>().inner().clone();
    let watch = begin(app);
    aside(move || {
        Ok(match window(&at) {
            true => desktop::propose(&at, &show, &platform, &watch)?,
            false => job::propose(&at, &show, tall, &watch)?,
        })
    })
    .await
}

// Gives the folder of the new recording.
#[tauri::command]
pub async fn demo_film(
    app: AppHandle,
    recorder: State<'_, Recorder>,
    shot: Shot,
) -> Result<String, Stop> {
    if recorder.is_busy() {
        return Err(RECORDING.to_string().into());
    }
    shot.check()?;
    let watch = begin(app.clone());
    aside(move || {
        let folder = if window(&shot.at) {
            let (platform, recorder) = (app.state::<Arc<Platform>>(), app.state::<Recorder>());
            let hooks = TakeHooks::from_app(&app);
            desktop::film(&shot, &job::new_name(), &platform, &recorder, hooks, &watch)?
        } else {
            job::film(&shot, held(&OPEN).take(), &watch)?.0
        };
        Ok(folder.to_string_lossy().into_owned())
    })
    .await
}

#[tauri::command]
pub fn demo_stop() {
    if let Some(stop) = held(&RUNNING).as_ref() {
        stop.store(true, Ordering::Relaxed);
    }
}

// Opens the page in a window of TCursor's own browser. Nothing looks on while the person is in there.
#[tauri::command]
pub async fn demo_open(at: String) -> Result<(), Stop> {
    aside(move || {
        let site = Site::of(&at)?;
        let mut web = Browser::start(true)?;
        web.talk
            .ask("Page.navigate", json!({"url": site.address}))?;
        *held(&OPEN) = Some(web);
        Ok(())
    })
    .await
}

#[tauri::command(async)]
pub fn demo_close() {
    held(&OPEN).take();
}
