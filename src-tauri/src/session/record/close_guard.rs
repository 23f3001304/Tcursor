use tauri::Manager;

use crate::session::record::recorder::Recorder;
use crate::session::record::recorder_stop::stop_recording;

pub async fn finish_and_close(app: tauri::AppHandle) {
    // A take that is only just starting is waited for, and then stopped like any other.
    let app1 = app.clone();
    let there = move || app1.state::<Recorder>().is_recording();
    let there = tauri::async_runtime::spawn_blocking(there).await;
    if there.unwrap_or(false) {
        let _ = stop_recording(app.clone()).await;
    } else {
        let app2 = app.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || {
            let recorder = app2.state::<Recorder>();
            while recorder.is_busy() {
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
        })
        .await;
    }
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.close();
    }
}
