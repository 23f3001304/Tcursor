use super::super::target::{self, monitor_at};
use super::frames::{Cap, CapFlags, EncoderSpec, FrameTimes};
use super::hold::BEAT;
use super::watch::{self, SendWatch};
use crate::domain::time::Clock;
use crate::ports::capture::{OnSize, TargetId};
use crate::session::record::pause_totals::PauseTotals;
use crate::session::record::video_sink::VideoStopped;
use crate::session::record::Notify;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;
use windows_capture::capture::{CaptureControl, GraphicsCaptureApiHandler};
use windows_capture::monitor::Monitor;
use windows_capture::settings::{
    ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings,
    MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings, TryIntoCaptureItemWithType,
};

pub(crate) fn target_bitrate(w: u32, h: u32) -> u32 {
    (w as u64 * h as u64 * 12).clamp(8_000_000, 80_000_000) as u32
}

pub struct GpuRecorder {
    pub(super) control: CaptureControl<Cap, anyhow::Error>,
    pub(super) frame_ts: FrameTimes,
    pub(super) watch: Arc<SendWatch>,
    pub(super) path: String,
}

pub struct GpuStart {
    pub clock: Arc<dyn Clock>,
    pub paused: Arc<AtomicBool>,
    pub totals: Arc<PauseTotals>,
    pub ended: Notify,
    pub fps: u32,
    pub with_cursor: bool,
    pub on_size: Option<OnSize>,
}

fn launch<T: TryIntoCaptureItemWithType + Send + 'static>(
    item: T,
    cfg: &GpuStart,
    flags: CapFlags,
) -> anyhow::Result<CaptureControl<Cap, anyhow::Error>> {
    let cursor = if cfg.with_cursor {
        CursorCaptureSettings::WithCursor
    } else {
        CursorCaptureSettings::WithoutCursor
    };
    let interval = MinimumUpdateIntervalSettings::Custom(std::time::Duration::from_micros(
        1_000_000 / cfg.fps.max(1) as u64,
    ));
    let control = Cap::start_free_threaded(Settings::new(
        item,
        cursor,
        DrawBorderSettings::WithoutBorder,
        SecondaryWindowSettings::Default,
        interval,
        DirtyRegionSettings::Default,
        ColorFormat::Bgra8,
        flags,
    ))?;
    let cap = Arc::downgrade(&control.callback());
    watch::every(BEAT, move || {
        let Some(cap) = cap.upgrade() else {
            return false;
        };
        let beat = cap.try_lock().map(|mut c| c.beat());
        beat.unwrap_or(true)
    });
    Ok(control)
}

pub(super) fn start_capture(
    cfg: &GpuStart,
    target_id: Option<&str>,
    flags: CapFlags,
) -> anyhow::Result<CaptureControl<Cap, anyhow::Error>> {
    use windows_capture::window::Window;

    match TargetId::from_arg(target_id) {
        TargetId::Window(handle) => {
            return launch(Window::from_raw_hwnd(handle as usize as *mut _), cfg, flags);
        }
        TargetId::Display(index) => {
            if let Some(monitor) = monitor_at(index) {
                return launch(monitor, cfg, flags);
            }
        }
        TargetId::Primary => {}
    }

    launch(Monitor::primary()?, cfg, flags)
}

impl GpuRecorder {
    pub fn start(
        mut cfg: GpuStart,
        target_id: Option<&str>,
        video_path: &str,
    ) -> anyhow::Result<Self> {
        let frame_ts: FrameTimes = Arc::new(std::sync::Mutex::new(Vec::new()));
        let live = Arc::new(SendWatch::default());
        let flags = CapFlags {
            enc: EncoderSpec {
                fps: cfg.fps,
                path: video_path.to_string(),
            },
            clock: cfg.clock.clone(),
            frame_ts: frame_ts.clone(),
            paused: cfg.paused.clone(),
            totals: cfg.totals.clone(),
            ended: cfg.ended.clone(),
            watch: live.clone(),
            seed: None,
            on_size: cfg.on_size.take(),
        };
        let control = start_capture(&cfg, target_id, flags)?;
        watch::guard(&live, cfg.ended.clone());
        Ok(Self {
            control,
            frame_ts,
            watch: live,
            path: video_path.to_string(),
        })
    }

    pub fn ready_for(&self, target_id: Option<&str>) -> Result<(), String> {
        if !target::exists(target_id) {
            return Err("That window or display is no longer there. Still recording.".into());
        }
        target::unminimise(target_id);
        let cap = self.control.callback();
        let free = cap.try_lock_for(Duration::from_secs(3)).is_some();
        if self.watch.is_stuck() || !free {
            return Err(watch::ENCODER_STUCK.into());
        }
        Ok(())
    }

    pub fn frame_times(&self) -> FrameTimes {
        self.frame_ts.clone()
    }

    pub fn stop(self) -> VideoStopped {
        let Self {
            control,
            frame_ts,
            watch,
            path,
        } = self;
        let seen = frame_ts.clone();
        let error = watch::finish_or_give_up(path.as_ref(), &watch, move || {
            let cap = control.callback();
            let ended = control.stop().err();
            let failed = cap.lock().close();
            let empty = seen.lock().unwrap_or_else(|e| e.into_inner()).is_empty();
            failed.or(ended
                .filter(|_| empty)
                .map(|e| format!("gpu capture stop: {e:?}")))
        });
        let frame_ts = frame_ts.lock().unwrap_or_else(|e| e.into_inner()).clone();
        VideoStopped {
            frames: frame_ts.len() as u64,
            frame_ts,
            error,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitrate_scales_with_pixels_and_clamps() {
        assert_eq!(target_bitrate(1920, 1080), 24_883_200);
        assert_eq!(target_bitrate(320, 240), 8_000_000);
        assert_eq!(target_bitrate(3840, 2160), 80_000_000);
    }
}
