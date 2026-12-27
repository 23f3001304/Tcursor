use crate::export::preview::session::WarmSlot;
use crate::platform::Platform;
use crate::ports::system::SystemPort;
use crate::session::paths::ProjectPaths;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::ipc::Response;

use reel::Reel;
use roll::Stage;

pub(crate) mod reel;
pub(crate) mod roll;

pub(crate) const FPS: u32 = 60;

// The playing preview: the export's own pictures, drawn a little ahead of the playhead.
#[derive(Default)]
pub struct PlaySession {
    now: Mutex<Option<Arc<Reel>>>,
    stage: WarmSlot<Stage>,
}

impl PlaySession {
    // The one that has to make room. Commands may overtake each other, so an older run than the one
    // there is turned down.
    fn begin(&self, next: &Arc<Reel>) -> Result<Option<Arc<Reel>>, String> {
        let mut now = self.now.lock().unwrap_or_else(|e| e.into_inner());
        match now.as_ref().is_some_and(|r| r.id > next.id) {
            true => Err("a newer run is on".into()),
            false => Ok(now.replace(next.clone())),
        }
    }

    fn end(&self, id: u64) -> Option<Arc<Reel>> {
        let mut now = self.now.lock().unwrap_or_else(|e| e.into_inner());
        now.take_if(|r| r.id == id)
    }

    fn reel(&self, id: u64) -> Option<Arc<Reel>> {
        let now = self.now.lock().unwrap_or_else(|e| e.into_inner());
        now.clone().filter(|r| r.id == id)
    }

    // Draws until the end, or until the reel is stopped. Two never draw at once: the second waits for
    // the first to put the stage back.
    pub(crate) fn roll(
        &self,
        reel: &Reel,
        folder: &str,
        system: &dyn SystemPort,
    ) -> Result<(), String> {
        let paths = ProjectPaths {
            folder: PathBuf::from(folder),
        };
        let doc = crate::edit::seed::load_or_seed(&paths);
        self.stage.with(
            |s: Stage| s.fits(folder, &doc).then_some(s),
            || match reel.stopped() {
                true => Err("stopped".into()),
                false => Stage::open(&paths, &doc, system).map_err(|e| e.to_string()),
            },
            |s| match reel.stopped() {
                true => Ok(()),
                false => s.roll(&doc, reel).map_err(|e| e.to_string()),
            },
        )
    }
}

#[tauri::command]
pub async fn play_open(
    id: u64,
    folder: String,
    out_ms: u32,
    app: tauri::AppHandle,
) -> Result<(), String> {
    use tauri::Manager;
    let session = app.state::<PlaySession>();
    let reel = Arc::new(Reel::new(id, out_ms));
    if let Some(old) = session.begin(&reel)? {
        old.stop().await;
    }
    std::thread::spawn({
        let app = app.clone();
        move || {
            let platform = app.state::<Arc<Platform>>();
            let session = app.state::<PlaySession>();
            reel.end(session.roll(&reel, &folder, platform.system.as_ref()));
        }
    });
    Ok(())
}

// The next picture that is ready: its frame number, then a JPEG. Empty once there are no more.
#[tauri::command]
pub async fn play_next(id: u64, out_ms: u32, app: tauri::AppHandle) -> Result<Response, String> {
    use tauri::Manager;
    let reel = app.state::<PlaySession>().reel(id);
    match reel {
        Some(r) => Ok(Response::new(r.next(out_ms).await?.unwrap_or_default())),
        None => Ok(Response::new(Vec::new())),
    }
}

#[tauri::command]
pub async fn play_stop(id: u64, app: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    let session = app.state::<PlaySession>();
    if let Some(old) = session.end(id) {
        old.stop().await;
    }
    Ok(())
}

#[cfg(test)]
#[path = "play_tests.rs"]
mod tests;
