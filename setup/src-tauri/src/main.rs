// TCursor Setup: our own window over the silent NSIS installer and uninstaller. It looks at what is
// on the computer first, and installs, updates, repairs or removes accordingly.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod child;
mod commands;
mod found;
mod handover;
mod install;
mod job;
mod log;
mod payload;
mod product;
mod programs;
mod progress;
mod registry;
mod remove;
mod settings;
mod single;
#[cfg(test)]
mod trial;

use std::process::ExitCode;
use tauri::{Emitter, WebviewWindowBuilder, WindowEvent};

fn main() -> ExitCode {
    if let Some(code) = handover::elsewhere() {
        return code;
    }
    if !single::is_first() {
        return ExitCode::SUCCESS;
    }
    log::line("setup window opened");
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::start_install,
            commands::start_remove,
            commands::launch_app,
            commands::setup_info,
            commands::license_text,
            commands::copy_log,
            commands::allow_close,
        ])
        .setup(|app| {
            let window = &app.config().app.windows[0];
            WebviewWindowBuilder::from_config(app.handle(), window)?
                .data_directory(handover::temp().join("web"))
                .build()?;
            Ok(())
        })
        // Esc, the window's own close button and Alt+F4 all arrive here. In the middle of a job they
        // are answered by a line in the window, never by an OS dialog; the UI replies with
        // `allow_close`.
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if !commands::may_close() {
                    api.prevent_close();
                    let _ = window.emit("setup://close-request", ());
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running TCursor Setup");
    ExitCode::SUCCESS
}
