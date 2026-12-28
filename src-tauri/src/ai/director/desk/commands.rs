use super::choice::{self, Change, Choice, Way};
use super::run::{self, Kept, KEY_NAME};
use super::waiting;
use crate::ai::director::draft::plan::Plan;
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::drive::claude::MODELS;
use crate::ai::director::drive::mcp;
use crate::ai::error::AiError;
use crate::ai::plan::schema::AiAsk;
use crate::make::watch;
use crate::platform::secrets;
use crate::ports::secrets::Secret;
use crate::session::paths::ProjectPaths;
use crate::shoot::run::Watch;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::Emitter;

#[derive(Serialize)]
pub struct ModelLine {
    id: &'static str,
    name: &'static str,
    say: &'static str,
}

// What the interface may know. Of the key only whether there is one.
#[derive(Serialize)]
pub struct Status {
    way: Way,
    model: String,
    agreed: bool,
    developer: bool,
    key: bool,
    models: Vec<ModelLine>,
    mcp_line: String,
}

fn status(c: Choice) -> Status {
    Status {
        way: c.way,
        model: c.model,
        agreed: c.agreed,
        developer: c.developer,
        key: secrets().get(KEY_NAME).is_some(),
        models: MODELS
            .iter()
            .map(|m| ModelLine {
                id: m.id,
                name: m.name,
                say: m.say,
            })
            .collect(),
        mcp_line: mcp::add_line(),
    }
}

fn paths(folder: String) -> ProjectPaths {
    ProjectPaths {
        folder: folder.into(),
    }
}

async fn aside<T: Send + 'static>(
    f: impl FnOnce() -> T + Send + 'static,
) -> Result<T, tauri::Error> {
    tauri::async_runtime::spawn_blocking(f).await
}

#[tauri::command]
pub async fn director_status() -> Result<Status, String> {
    let now = aside(|| status(Choice::load_from(&choice::path())));
    now.await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn director_choose(change: Change) -> Result<Status, String> {
    let now = aside(move || {
        let c = Choice::load_from(&choice::path()).with(change);
        c.save_to(&choice::path()).map_err(|e| e.to_string())?;
        Ok(status(c))
    });
    now.await.map_err(|e| e.to_string())?
}

// An empty key takes the stored one away.
#[tauri::command]
pub async fn director_set_key(key: String) -> Result<Status, String> {
    let secret = Secret::new(&key);
    let now = aside(move || {
        match secret {
            Some(s) => secrets().put(KEY_NAME, &s)?,
            None => secrets().forget(KEY_NAME)?,
        }
        Ok(status(Choice::load_from(&choice::path())))
    });
    now.await.map_err(|e| e.to_string())?
}

static RUNNING: Mutex<Option<HashMap<String, Arc<AtomicBool>>>> = Mutex::new(None);

// A new request for a recording ends the one before it.
fn begin(folder: &str) -> Arc<AtomicBool> {
    let stop = Arc::new(AtomicBool::new(false));
    let mut all = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
    let before = all
        .get_or_insert_default()
        .insert(folder.to_string(), stop.clone());
    if let Some(old) = before {
        old.store(true, Ordering::Relaxed);
    }
    stop
}

#[tauri::command]
pub fn director_stop(folder: String) {
    let all = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(stop) = all.as_ref().and_then(|a| a.get(&folder)) {
        stop.store(true, Ordering::Relaxed);
    }
}

#[derive(Serialize, Clone)]
struct Now {
    folder: String,
    line: String,
}

#[derive(Serialize, Clone)]
struct Sketch {
    folder: String,
    pages: Vec<String>,
}

#[tauri::command]
pub async fn director_run(
    app: tauri::AppHandle,
    folder: String,
    ask: AiAsk,
) -> Result<Plan, AiError> {
    let stop = begin(&folder);
    let work = aside(move || {
        let p = paths(folder.clone());
        let driver = run::driver(&Choice::load_from(&choice::path()), secrets().as_ref(), &p)?;
        let (to, own) = (app.clone(), folder.clone());
        let drawn = move |pages: &[String]| {
            let now = Sketch {
                folder: own.clone(),
                pages: pages.to_vec(),
            };
            let _ = to.emit("director-sketch", now);
        };
        let tell = move |line: &str| {
            let now = Now {
                folder: folder.clone(),
                line: line.to_string(),
            };
            let _ = app.emit("director-now", now);
        };
        let made = tell.clone();
        let making = move |now: watch::Now| {
            made(&format!("{}, {:.0} %", now.line, now.part * 100.0));
        };
        let making = watch::Watch::new(making, stop.clone());
        let at_work = tell.clone();
        let filming = Watch::new(move |now| at_work(&now.line), stop.clone());
        tell("Reading what happens in the recording");
        let mut ws = Workspace::open(&p)?;
        ws.making.watch = making;
        ws.outside.watch = filming;
        ws.drawn = Some(Box::new(drawn));
        run::direct(driver.as_ref(), &mut ws, &ask, &tell, &stop)
    });
    work.await.map_err(|_| AiError::crashed())?
}

#[tauri::command]
pub async fn director_keep(folder: String, plan: Plan, off: Vec<String>) -> Result<Kept, String> {
    let kept = aside(move || run::keep(&paths(folder), &plan, &off));
    kept.await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn director_waiting(folder: String) -> Option<Plan> {
    let plan = aside(move || waiting::get(&paths(folder)));
    plan.await.ok().flatten()
}

#[tauri::command]
pub async fn director_drop_waiting(folder: String) {
    let _ = aside(move || waiting::clear(&paths(folder))).await;
}
