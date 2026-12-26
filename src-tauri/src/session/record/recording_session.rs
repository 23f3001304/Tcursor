use super::pause_clock::PauseClock;
use super::pause_totals::PauseTotals;
use super::video_sink::{copied, FrameTimes};
use crate::capture::frame::Frame;
use crate::capture::frame_source::FrameSource;
use crate::domain::time::Timestamp;
use crate::encode::frame_sink::FrameSink;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

const MAX_FAILED_PUSHES: u32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionState {
    Idle,
    Recording,
    Stopped,
}

pub struct RecordingSession {
    source: Box<dyn FrameSource>,
    sink: Box<dyn FrameSink>,
    state: SessionState,
    frames: u64,
    frame_ts: FrameTimes,
    pause_clock: PauseClock,
    mismatched: bool,
    last: Option<Frame>,
    failed_pushes: u32,
    failure: Option<String>,
}

impl RecordingSession {
    pub fn new(
        source: Box<dyn FrameSource>,
        sink: Box<dyn FrameSink>,
        totals: Arc<PauseTotals>,
        frame_ts: FrameTimes,
    ) -> Self {
        Self {
            source,
            sink,
            state: SessionState::Recording,
            frames: 0,
            frame_ts,
            pause_clock: PauseClock::new(totals),
            mismatched: false,
            last: None,
            failed_pushes: 0,
            failure: None,
        }
    }
    pub fn state(&self) -> SessionState {
        self.state
    }
    pub fn frames_written(&self) -> u64 {
        self.frames
    }
    pub fn frame_timestamps(&self) -> Vec<u64> {
        copied(&self.frame_ts)
    }
    pub fn dimension_mismatch(&self) -> bool {
        self.mismatched
    }

    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }

    fn encode(&mut self, mut frame: Frame) {
        let Some(tick) = self.pause_clock.tick(frame.ts.0, false) else {
            return;
        };
        frame.ts = Timestamp(tick.sync_ms);
        match self.sink.push(&frame) {
            Ok(true) => {
                self.frames += 1;
                let mut times = self.frame_ts.lock().unwrap_or_else(|e| e.into_inner());
                times.push(tick.sync_ms);
                drop(times);
                self.failed_pushes = 0;
                self.last = Some(frame);
            }
            Ok(false) => {}
            Err(e) => {
                eprintln!("frame sink push failed: {e}");
                self.failed_pushes += 1;
                if self.failed_pushes >= MAX_FAILED_PUSHES {
                    self.failure = Some(e.to_string());
                }
            }
        }
    }

    pub fn pump_once(&mut self) -> bool {
        let Some(frame) = self.source.next_frame() else {
            return false;
        };
        self.encode(frame);
        self.failure.is_none()
    }

    pub fn hold_last(&mut self, now_ms: u64, paused: bool) {
        let Some(mut frame) = self.last.take().filter(|_| self.failure.is_none()) else {
            return;
        };
        if paused {
            if let Err(e) = self.sink.split() {
                eprintln!("segment split failed: {e}");
                return;
            }
        }
        frame.ts = Timestamp(now_ms);
        self.encode(frame);
    }

    pub fn run_until_stopped(&mut self, stop: &AtomicBool) {
        while !stop.load(Ordering::SeqCst) {
            if !self.pump_once() {
                break;
            }
        }
    }

    pub fn run(&mut self, stop: &AtomicBool, paused: &AtomicBool) {
        let mut was_paused = false;
        while !stop.load(Ordering::SeqCst) {
            if paused.load(Ordering::SeqCst) {
                was_paused = true;
                if self.source.next_frame().is_none() {
                    break;
                }
            } else {
                if std::mem::take(&mut was_paused) {
                    if let Err(e) = self.sink.split() {
                        eprintln!("segment split failed: {e}");
                    }
                }
                if !self.pump_once() {
                    break;
                }
            }
        }
    }

    pub fn stop_and_finalize(mut self) -> std::io::Result<u64> {
        self.state = SessionState::Stopped;
        self.sink.finish()?;
        Ok(self.frames)
    }
}

#[cfg(test)]
#[path = "recording_session_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "recording_session_dim_tests.rs"]
mod dim_tests;
