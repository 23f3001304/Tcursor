use crate::export::pipeline::exporter::Cancelled;
use crate::export::settings::ExportSettings;
use crate::platform::Platform;
use crate::session::paths::ProjectPaths;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter};

pub(crate) fn panic_text(p: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = p.downcast_ref::<&str>() {
        return (*s).to_string();
    }
    if let Some(s) = p.downcast_ref::<String>() {
        return s.clone();
    }
    "unknown panic".to_string()
}

// One export at a time: two would write the same unfinished file.
#[derive(Default)]
struct Turn {
    taken: AtomicBool,
    stop: AtomicBool,
}

static TURN: Turn = Turn {
    taken: AtomicBool::new(false),
    stop: AtomicBool::new(false),
};

impl Turn {
    fn take(&self) -> bool {
        let free = !self.taken.swap(true, Ordering::SeqCst);
        if free {
            self.stop.store(false, Ordering::SeqCst);
        }
        free
    }
}

#[tauri::command]
pub fn cancel_export() {
    TURN.stop.store(true, Ordering::SeqCst);
}

pub fn run_export(app: AppHandle, folder: String, settings: ExportSettings) -> Result<(), String> {
    use tauri::Manager;
    if !TURN.take() {
        return Err("Another video is being exported. Wait for it, or cancel it first.".into());
    }
    let platform = app.state::<Arc<Platform>>().inner().clone();
    std::thread::spawn(move || {
        let paths = ProjectPaths {
            folder: std::path::PathBuf::from(&folder),
        };
        let final_path = paths
            .folder
            .join(format!("final.{}", settings.format.extension()));
        let app2 = app.clone();
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            crate::export::pipeline::exporter::export(
                &paths,
                settings,
                platform.system.as_ref(),
                &TURN.stop,
                move |p| {
                    let _ = app2.emit("export-progress", p);
                    crate::shell::brand_icon::set_export_progress(&app2, Some(p));
                },
            )
        }))
        .unwrap_or_else(|p| Err(anyhow::anyhow!("export panicked: {}", panic_text(p))));
        crate::shell::brand_icon::set_export_progress(&app, None);
        TURN.taken.store(false, Ordering::SeqCst);
        match res {
            Ok(warnings) => {
                for w in warnings {
                    let _ = app.emit("export-warning", w);
                }
                let _ = app.emit("export-done", final_path.to_string_lossy().into_owned());
            }
            Err(e) if e.is::<Cancelled>() => {
                let _ = app.emit("export-cancelled", ());
            }
            Err(e) => {
                let _ = app.emit("export-error", format!("{e:#}"));
            }
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_export_waits_its_turn_and_starts_uncancelled() {
        let turn = Turn::default();
        assert!(turn.take());
        assert!(!turn.take(), "the first one is still writing");
        turn.stop.store(true, Ordering::SeqCst);
        turn.taken.store(false, Ordering::SeqCst);
        assert!(turn.take() && !turn.stop.load(Ordering::SeqCst));
    }
}
