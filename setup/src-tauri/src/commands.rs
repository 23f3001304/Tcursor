//! What the window asks for. Every decision is made on this side; `ui/app.js` only paints.

use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::AppHandle;

use crate::found::{self, State};
use crate::progress::EXPECTED_BYTES;
use crate::programs::{self, PATIENCE};
use crate::{install, job, log, payload, remove};

/// `src-tauri/installer/eula.rtf` flattened to text at build time.
const LICENSE: &str = include_str!(concat!(env!("OUT_DIR"), "/eula.txt"));

static CLOSE_ALLOWED: AtomicBool = AtomicBool::new(false);

#[derive(serde::Serialize)]
pub struct Info {
    version: String,
    /// The version that is here, or nothing.
    installed: Option<String>,
    state: State,
    /// This is the uninstaller: it has nothing to install.
    remover: bool,
    /// TCursor is running.
    open: bool,
    destination: String,
    log_path: String,
    /// 0 when this build could not measure the payload; the UI then drops the size.
    expected_mb: u64,
}

/// Asked at the start, and again whenever the window comes back to the front.
#[tauri::command]
pub fn setup_info() -> Info {
    let found = found::look();
    let version = env!("CARGO_PKG_VERSION");
    Info {
        version: version.into(),
        installed: found.version().map(Into::into),
        state: found.state(version),
        remover: !payload::is_there(),
        open: programs::is_open(),
        destination: found::destination(&found).display().to_string(),
        log_path: log::path().display().to_string(),
        expected_mb: EXPECTED_BYTES / (1024 * 1024),
    }
}

#[tauri::command]
pub fn start_install(app: AppHandle) {
    job::start(app, |say| install::install(&found::look(), &PATIENCE, say));
}

#[tauri::command]
pub fn start_remove(app: AppHandle, settings: bool) {
    job::start(app, move |say| remove::remove(&found::look(), settings, &PATIENCE, say));
}

/// Opens the installed TCursor, or brings the one that is open to the front.
#[tauri::command]
pub fn launch_app() -> Result<(), String> {
    if programs::show() {
        return Ok(());
    }
    let app = found::look().app().ok_or("TCursor is not on this computer.")?;
    log::line(format!("opening {}", app.display()));
    Command::new(&app).spawn().map(|_| ()).map_err(|e| {
        let message = format!("TCursor would not open. {e}");
        log::line(&message);
        log::flush();
        message
    })
}

#[tauri::command]
pub fn license_text() -> &'static str {
    LICENSE
}

/// The log text, also mirrored to disk so the named path is up to date when the user goes looking.
#[tauri::command]
pub fn copy_log() -> String {
    log::flush();
    log::text()
}

/// Close past the "Not finished yet" guard in `main`.
#[tauri::command]
pub fn allow_close(window: tauri::Window) {
    CLOSE_ALLOWED.store(true, Ordering::SeqCst);
    log::line("closed by the user while a job was running");
    log::flush();
    let _ = window.close();
}

pub fn may_close() -> bool {
    !job::busy() || CLOSE_ALLOWED.load(Ordering::SeqCst)
}
