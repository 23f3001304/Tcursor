//! One job at a time (install or uninstall), and what the window hears of it: `setup://tick` while
//! it runs and `setup://done` at its end.

use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter};

use crate::log;
use crate::progress::Step;

static RUNNING: AtomicBool = AtomicBool::new(false);

/// Why a job ended early.
#[derive(Debug, PartialEq, Eq)]
pub enum Stop {
    /// TCursor is still open. Nothing was changed.
    StillOpen,
    Failed(String),
}

pub fn failed<T>(what: impl Into<String>) -> Result<T, Stop> {
    Err(Stop::Failed(what.into()))
}

#[derive(Clone, serde::Serialize)]
struct Done {
    ok: bool,
    still_open: bool,
    message: String,
}

pub fn busy() -> bool {
    RUNNING.load(Ordering::SeqCst)
}

/// Runs `work` on its own thread. A second start while one runs does nothing.
pub fn start(app: AppHandle, work: impl FnOnce(&dyn Fn(Step)) -> Result<(), Stop> + Send + 'static) {
    if RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let ended = work(&|step| {
            let _ = app.emit("setup://tick", step);
        });
        RUNNING.store(false, Ordering::SeqCst);
        log::line(match &ended {
            Ok(()) => "done".to_string(),
            Err(stop) => format!("stopped: {stop:?}"),
        });
        log::flush();
        let still_open = ended == Err(Stop::StillOpen);
        let ok = ended.is_ok();
        let message = match ended {
            Err(Stop::Failed(message)) => message,
            _ => String::new(),
        };
        let _ = app.emit("setup://done", Done { ok, still_open, message });
    });
}
