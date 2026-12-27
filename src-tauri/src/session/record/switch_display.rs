use std::sync::Arc;
use tauri::{AppHandle, State};

use crate::events::follow::Source;
use crate::platform::Platform;
use crate::ports::capture::{CaptureRequest, TargetId};
use crate::session::paths::ProjectPaths;
use crate::session::record::emit::emitter;
use crate::session::record::recorder::Recorder;
use crate::session::record::segments::{log_sizes, recording_ms};
use crate::session::sync::DisplaySwitch;

#[tauri::command(async)]
pub fn switch_display(
    target_id: String,
    recorder: State<'_, Recorder>,
    platform: State<'_, Arc<Platform>>,
    app: AppHandle,
) -> Result<(), String> {
    let mut guard = recorder.inner.lock().unwrap_or_else(|e| e.into_inner());
    let running = guard.as_mut().ok_or("not recording")?;

    let target = TargetId::from_arg(Some(&target_id));
    let paths = ProjectPaths {
        folder: std::path::PathBuf::from(&running.folder),
    };
    let at_ms = recording_ms(running.clock.as_ref(), &running.paused_totals);
    let req = CaptureRequest {
        target,
        output: paths.video(),
        fps: platform.system.primary_refresh_hz().min(60),
        with_cursor: false,
        prefer_compatibility: false,
        clock: running.clock.clone(),
        stop: running.stop.clone(),
        paused: running.paused.clone(),
        totals: running.paused_totals.clone(),
        ended: emitter(&app, "record-ended-early"),
        on_size: Some(log_sizes(running.segments.clone(), target, Some(at_ms))),
    };
    let g = platform.capture.bounds(&target);
    running
        .segments
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .displays
        .push(DisplaySwitch {
            at_ms,
            target_id: target_id.clone(),
            w: g.w,
            h: g.h,
        });
    if let Err(e) = running.video.switch(req) {
        running
            .segments
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .displays
            .retain(|d| d.at_ms != at_ms);
        return Err(e);
    }

    running.mouse.follow(Source {
        target,
        at: platform.capture.bounds(&target),
        canvas: running.screen,
        scaled: true,
    });
    Ok(())
}
