use super::desk::Desk;
use super::told::{All, Now};
use super::{Place, ALL};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use tauri::{AppHandle, Emitter};

#[derive(Serialize, Clone)]
struct Far {
    key: &'static str,
    far: f32,
}

fn desk(app: AppHandle) -> Arc<Desk> {
    static DESK: OnceLock<Arc<Desk>> = OnceLock::new();
    let open = || {
        let tell = move |now: Now| {
            let _ = match now {
                Now::All(all) => app.emit("models-now", all),
                Now::Far(key, far) => app.emit("models-far", Far { key, far }),
            };
        };
        Desk::new(Place::of_user(), &ALL, Box::new(tell))
    };
    DESK.get_or_init(open).clone()
}

async fn at_desk(
    app: AppHandle,
    f: impl FnOnce(&Arc<Desk>) -> Result<(), String> + Send + 'static,
) -> Result<All, String> {
    let work = tauri::async_runtime::spawn_blocking(move || {
        let desk = desk(app);
        f(&desk)?;
        Ok(desk.all())
    });
    work.await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn models_all(app: AppHandle) -> Result<All, String> {
    at_desk(app, |_| Ok(())).await
}

// INVARIANT: only the button that names the size calls this. No AI can.
#[tauri::command]
pub async fn models_fetch(app: AppHandle, key: String) -> Result<All, String> {
    at_desk(app, move |d| d.fetch(&key)).await
}

#[tauri::command]
pub async fn models_stop(app: AppHandle, key: String) -> Result<All, String> {
    at_desk(app, move |d| {
        d.stop(&key);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn models_remove(app: AppHandle, key: String) -> Result<All, String> {
    at_desk(app, move |d| d.remove(&key)).await
}

#[tauri::command]
pub async fn models_move(app: AppHandle, folder: PathBuf) -> Result<All, String> {
    at_desk(app, move |d| d.shift(&folder)).await
}
