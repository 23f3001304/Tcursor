use crate::audio::wav_writer::WavWriter;
use crate::domain::time::Clock;
use crate::session::record::pause_totals::PauseTotals;
use crate::session::record::Notify;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

const GAP_MS: u64 = 40;
const MAX_LATENCY_MS: u64 = 500;
const QUIET_MS: u64 = 1000;
const FLUSH_MS: u64 = 2000;

#[derive(Clone)]
pub struct TrackClock {
    pub clock: Arc<dyn Clock>,
    pub totals: Arc<PauseTotals>,
    pub started: Arc<AtomicU64>,
}

pub struct Alarm {
    kind: &'static str,
    notify: Notify,
    raised: AtomicBool,
}

impl Alarm {
    pub fn new(kind: &'static str, notify: Notify) -> Arc<Self> {
        Arc::new(Self {
            kind,
            notify,
            raised: AtomicBool::new(false),
        })
    }

    pub fn raise(&self, cause: &dyn std::fmt::Display) {
        eprintln!("{} audio: {cause}", self.kind);
        if !self.raised.swap(true, Ordering::SeqCst) {
            (self.notify)(&format!(
                "The {} audio stopped during this take ({cause}). The rest is still recording.",
                self.kind
            ));
        }
    }
}

pub fn latency_ms(info: &cpal::InputCallbackInfo) -> u64 {
    let ts = info.timestamp();
    let lat = ts.callback.duration_since(&ts.capture).unwrap_or_default();
    lat.as_millis() as u64
}

pub struct Track {
    wav: WavWriter,
    time: TrackClock,
    rate: u64,
    channels: u64,
    written: u64,
    end_ms: u64,
    flushed_ms: u64,
}

impl Track {
    pub fn create(path: &str, rate: u32, channels: u16, time: TrackClock) -> std::io::Result<Self> {
        Ok(Self {
            wav: WavWriter::create(path, rate, channels)?,
            time,
            rate: rate.max(1) as u64,
            channels: channels.max(1) as u64,
            written: 0,
            end_ms: 0,
            flushed_ms: 0,
        })
    }

    fn stamp(&self, latency_ms: u64) -> u64 {
        let late = if latency_ms > MAX_LATENCY_MS {
            0
        } else {
            latency_ms
        };
        let raw = self.time.clock.now_ms().saturating_sub(late);
        self.time.totals.stamp_ms(raw).max(1)
    }

    fn silence_until(&mut self, at_ms: u64) -> std::io::Result<()> {
        let start = self.time.started.load(Ordering::SeqCst);
        let due = at_ms.saturating_sub(start) * self.rate / 1000;
        let frames = due.saturating_sub(self.written);
        self.written += frames;
        self.end_ms = at_ms;
        self.wav.write_silence(frames * self.channels)
    }

    pub fn write(&mut self, latency_ms: u64, samples: &[i16]) -> std::io::Result<()> {
        if samples.is_empty() {
            return Ok(());
        }
        let at = self.stamp(latency_ms);
        if self.time.started.load(Ordering::SeqCst) == 0 {
            self.time.started.store(at, Ordering::SeqCst);
        } else if at > self.end_ms + GAP_MS {
            self.silence_until(at)?;
        }
        let frames = samples.len() as u64 / self.channels;
        self.written += frames;
        self.end_ms = at + frames * 1000 / self.rate;
        self.wav.append(samples)
    }

    // Called all the time. Also makes the file so far a complete one, for a crash.
    pub fn keep_up(&mut self) -> std::io::Result<()> {
        let now = self.stamp(0);
        if now >= self.flushed_ms + FLUSH_MS {
            self.flushed_ms = now;
            self.wav.flush()?;
        }
        if self.time.started.load(Ordering::SeqCst) == 0 || now <= self.end_ms + QUIET_MS {
            return Ok(());
        }
        self.silence_until(now - MAX_LATENCY_MS)
    }

    pub fn finalize(self) -> std::io::Result<()> {
        self.wav.finalize()
    }
}

#[cfg(test)]
#[path = "track_tests.rs"]
mod tests;
