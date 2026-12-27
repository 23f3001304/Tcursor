mod life;
mod sheet;

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Manager};

use crate::platform::Platform;
use crate::ports::system::WindowHandle;
use life::Life;

static LIFE: Life = Life::new();
static EXPORTED: AtomicU8 = AtomicU8::new(0);

// The size of a big icon where one point is one pixel. The taskbar makes it smaller itself.
const POINTS: f64 = 32.0;

pub fn start(window: WindowHandle, scale: f64, platform: Arc<Platform>) {
    set_moving(crate::settings::store::load().ui.animated_brand);
    let size = (POINTS * scale).round().clamp(16.0, 256.0) as u32;
    std::thread::spawn(move || LIFE.show(platform.system.as_ref(), window, size));
}

pub fn set_moving(moves: bool) {
    LIFE.change(|m| m.moves = moves);
}

pub fn set_recording(recording: bool) {
    LIFE.change(|m| m.recording = recording);
}

// Nothing says here whether an export worked. One that got to its end did.
fn worked(before: u8, pct: Option<u8>) -> bool {
    pct.is_none() && before >= 99
}

pub fn set_export_progress(app: &AppHandle, pct: Option<u8>) {
    if worked(EXPORTED.swap(pct.unwrap_or(0), Ordering::SeqCst), pct) {
        LIFE.change(|m| m.hops += 1);
    }
    let Some(win) = app.get_webview_window("main") else {
        return;
    };
    let _ = win.set_progress_bar(progress_state(pct));
}

fn progress_state(pct: Option<u8>) -> tauri::window::ProgressBarState {
    use tauri::window::{ProgressBarState, ProgressBarStatus};
    match pct {
        Some(p) => ProgressBarState {
            status: Some(ProgressBarStatus::Normal),
            progress: Some(p.min(100) as u64),
        },
        None => ProgressBarState {
            status: Some(ProgressBarStatus::None),
            progress: None,
        },
    }
}

#[cfg(test)]
#[path = "brand_icon_tests.rs"]
mod tests;
