pub mod gpu;
pub mod legacy;
mod live;
mod picture;
pub mod target;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;

use crate::domain::time::Clock;
use crate::ports::capture::{
    CaptureGeometry, CapturePort, CaptureRequest, CaptureTarget, OnPicture, OnSize, TargetId,
    TargetPicture, VideoSink as VideoSinkPort,
};
use crate::session::record::pause_totals::PauseTotals;
use crate::session::record::video_sink::{copied, FrameTimes, VideoStopped};
use crate::session::record::Notify;
use gpu::record::{GpuRecorder, GpuStart};

const NO_GPU: &str = "switching needs the GPU encoder; turn the compatibility encoder off";

pub enum VideoSink {
    Gpu(GpuRecorder),
    Ffmpeg {
        thread: JoinHandle<VideoStopped>,
        halt: Arc<AtomicBool>,
        stopper: Option<Box<dyn FnOnce() + Send>>,
        frame_ts: FrameTimes,
    },
    Dead(FrameTimes),
}

pub struct VideoStart {
    pub legacy: bool,
    pub clock: Arc<dyn Clock>,
    pub stop: Arc<AtomicBool>,
    pub paused: Arc<AtomicBool>,
    pub totals: Arc<PauseTotals>,
    pub ended: Notify,
    pub fps: u32,
    pub with_cursor: bool,
    pub on_size: Option<OnSize>,
}

impl VideoStart {
    fn gpu(&mut self) -> GpuStart {
        GpuStart {
            clock: self.clock.clone(),
            paused: self.paused.clone(),
            totals: self.totals.clone(),
            ended: self.ended.clone(),
            fps: self.fps,
            with_cursor: self.with_cursor,
            on_size: self.on_size.take(),
        }
    }
}

pub struct Win32Capture;

pub struct Win32Sink {
    sink: VideoSink,
    stop: Arc<AtomicBool>,
}

fn start_video(
    mut cfg: VideoStart,
    target_id: Option<&str>,
    video_path: &str,
) -> Result<(VideoSink, CaptureGeometry), String> {
    target::unminimise(target_id);
    let b = target::get_target_bounds(target_id);
    let geometry = CaptureGeometry {
        w: (b.w & !1).max(2),
        h: (b.h & !1).max(2),
        ..b
    };
    if !cfg.legacy {
        match GpuRecorder::start(cfg.gpu(), target_id, video_path) {
            Ok(r) => return Ok((VideoSink::Gpu(r), geometry)),
            Err(e) => eprintln!("GPU encoder unavailable ({e}); falling back to ffmpeg"),
        }
    }
    let sink = legacy::start_ffmpeg(cfg, target_id, video_path, (geometry.w, geometry.h))?;
    Ok((sink, geometry))
}

impl VideoSink {
    fn switch(&mut self, mut cfg: VideoStart, target_id: &str) -> Result<(), String> {
        let VideoSink::Gpu(live) = self else {
            return Err(NO_GPU.into());
        };
        live.ready_for(Some(target_id))?;
        let dead = VideoSink::Dead(live.frame_times());
        let VideoSink::Gpu(rec) = std::mem::replace(self, dead) else {
            return Err(NO_GPU.into());
        };
        match rec.restart(cfg.gpu(), Some(target_id)) {
            Ok(r) => {
                *self = VideoSink::Gpu(r);
                Ok(())
            }
            Err(e) => {
                let why = format!("The switch failed and ended the recording ({e}).");
                (cfg.ended)(&why);
                Err(why)
            }
        }
    }

    fn frame_times(&self) -> Vec<u64> {
        match self {
            VideoSink::Gpu(r) => copied(&r.frame_times()),
            VideoSink::Dead(frame_ts) | VideoSink::Ffmpeg { frame_ts, .. } => copied(frame_ts),
        }
    }

    fn stop_and_collect(self) -> VideoStopped {
        match self {
            VideoSink::Gpu(r) => r.stop(),
            VideoSink::Dead(ts) => {
                let frame_ts = copied(&ts);
                VideoStopped {
                    frames: frame_ts.len() as u64,
                    frame_ts,
                    error: None,
                }
            }
            VideoSink::Ffmpeg {
                thread,
                halt,
                stopper,
                ..
            } => {
                halt.store(true, Ordering::SeqCst);
                if let Some(s) = stopper {
                    s();
                }
                thread.join().unwrap_or(VideoStopped {
                    frames: 0,
                    frame_ts: Vec::new(),
                    error: Some("video thread panicked".into()),
                })
            }
        }
    }
}

fn video_start(req: CaptureRequest) -> VideoStart {
    VideoStart {
        legacy: req.prefer_compatibility,
        clock: req.clock,
        stop: req.stop,
        paused: req.paused,
        totals: req.totals,
        ended: req.ended,
        fps: req.fps,
        with_cursor: req.with_cursor,
        on_size: req.on_size,
    }
}

impl VideoSinkPort for Win32Sink {
    fn switch(&mut self, req: CaptureRequest) -> Result<(), String> {
        let target = req.target.to_string();
        self.sink.switch(video_start(req), &target)
    }

    fn frame_times(&self) -> Vec<u64> {
        self.sink.frame_times()
    }

    fn stop(self: Box<Self>) -> VideoStopped {
        let Win32Sink { sink, stop } = *self;
        stop.store(true, Ordering::SeqCst);
        sink.stop_and_collect()
    }

    fn supports_switch(&self) -> bool {
        matches!(self.sink, VideoSink::Gpu(_))
    }
}

impl CapturePort for Win32Capture {
    fn picture(&self, target: &TargetId, max_w: u32) -> Option<TargetPicture> {
        picture::of(target, max_w)
    }

    fn live(
        &self,
        target: &TargetId,
        max_w: u32,
        show: OnPicture,
    ) -> Result<Box<dyn Send>, String> {
        live::start(target, max_w, show)
    }

    fn list_targets(&self) -> Vec<CaptureTarget> {
        target::list_targets()
    }

    fn bounds(&self, target: &TargetId) -> CaptureGeometry {
        target::get_target_bounds(target.as_arg().as_deref())
    }

    fn start(
        &self,
        req: CaptureRequest,
    ) -> Result<(Box<dyn VideoSinkPort>, CaptureGeometry), String> {
        let stop = req.stop.clone();
        let path = req.output.to_string_lossy().into_owned();
        let target = req.target.as_arg();
        let (sink, geometry) = start_video(video_start(req), target.as_deref(), &path)?;
        Ok((Box::new(Win32Sink { sink, stop }), geometry))
    }
}

#[cfg(test)]
#[path = "window_tests.rs"]
mod window_tests;

#[cfg(test)]
#[path = "switch_tests.rs"]
mod tests;
