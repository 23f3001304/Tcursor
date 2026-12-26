use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use tauri::Manager;

use crate::ports::capture::VideoSink;
use crate::ports::input::{CursorShapePort, HotkeyPort, PointerPort};
use crate::session::paths::ProjectPaths;
use crate::session::project::recents;
use crate::session::record::keep::files::{save_sync, sync_log, Inputs};
use crate::session::record::recorder::Recorder;

#[derive(Serialize)]
pub struct RecordingResult {
    pub folder: String,
    pub frames: u64,
}

struct StoppingGuard<'a>(&'a Recorder);

impl Drop for StoppingGuard<'_> {
    fn drop(&mut self) {
        let _guard = self.0.inner.lock().unwrap_or_else(|e| e.into_inner());
        self.0.stopping.store(false, Ordering::SeqCst);
    }
}

#[tauri::command]
pub async fn stop_recording(app: tauri::AppHandle) -> Result<RecordingResult, String> {
    tauri::async_runtime::spawn_blocking(move || stop_blocking(&app))
        .await
        .map_err(|e| e.to_string())?
}

fn stop_blocking(app: &tauri::AppHandle) -> Result<RecordingResult, String> {
    let recorder = app.state::<Recorder>();
    stop_take(&recorder, &|| {
        crate::shell::brand_icon::set_recording(app, false)
    })
}

pub fn stop_take(recorder: &Recorder, claimed: &dyn Fn()) -> Result<RecordingResult, String> {
    let running = {
        let mut guard = recorder.inner.lock().unwrap_or_else(|e| e.into_inner());
        let running = guard.take().ok_or("not recording")?;
        recorder.stopping.store(true, Ordering::SeqCst);
        running
    };
    let _stopping = StoppingGuard(recorder);
    claimed();

    running.paused_totals.pause(running.clock.now_ms());
    running.stop.store(true, Ordering::SeqCst);
    running.mic_stop.store(true, Ordering::SeqCst);
    if let Some(t) = running.mic_thread {
        let _ = t.join();
    }
    if let Some(t) = running.system_thread {
        let _ = t.join();
    }

    if let Some(k) = running.keeper {
        k.stop();
    }
    let paths = ProjectPaths {
        folder: PathBuf::from(&running.folder),
    };
    let events = PointerPort::stop(running.mouse);
    let (actions, typing) = HotkeyPort::stop(running.keyboard);
    let inputs = Inputs {
        events,
        actions,
        typing,
        cursor: CursorShapePort::stop(running.cursor),
        screen: running.screen,
        started_unix_ms: running.started_unix_ms,
    };
    inputs.save(&paths, 0);

    let stopped = VideoSink::stop(running.video);
    let sync = sync_log(
        stopped.frame_ts,
        running.events_ms,
        &running.mic_start,
        &running.system_start,
        &running.segments,
    );
    save_sync(&paths, &sync, running.screen);
    recents::touch(&running.folder);
    if let Some(c) = running.claim {
        c.release();
    }

    match stopped.error {
        Some(e) => Err(e),
        None => Ok(RecordingResult {
            folder: running.folder,
            frames: stopped.frames,
        }),
    }
}
