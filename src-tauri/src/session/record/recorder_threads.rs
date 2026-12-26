use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;

use crate::audio::capture::cpal_mic::CpalMic;
use crate::audio::capture::system_audio::SystemAudio;
use crate::audio::level::LevelSlot;
use crate::audio::track::TrackClock;
use crate::session::record::Level;
use crate::session::record::Notify;

fn audio_warning(kind: &str, e: &impl std::fmt::Display) -> String {
    format!("No {kind} audio: that input could not be opened ({e}).")
}

pub const LEVEL_POLL_MS: u64 = 50;

fn poll_until_stopped(
    stop: &AtomicBool,
    slot: &Arc<LevelSlot>,
    level: &Option<Level>,
    keep_up: impl Fn(),
) {
    while !stop.load(Ordering::SeqCst) {
        std::thread::sleep(std::time::Duration::from_millis(LEVEL_POLL_MS));
        keep_up();
        if let Some(l) = level {
            l(slot.take());
        }
    }
}

pub fn spawn_mic_thread(
    mic_id: Option<String>,
    mic_path: String,
    stop: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    time: TrackClock,
    warn: Notify,
    level: Option<Level>,
) -> Option<JoinHandle<()>> {
    let id = mic_id?;
    std::thread::Builder::new()
        .name("mic".into())
        .spawn(move || {
            let slot = Arc::new(LevelSlot::new());
            let handle = match CpalMic::open(
                Some(&id),
                &mic_path,
                paused,
                time,
                Some(slot.clone()),
                warn.clone(),
            ) {
                Ok(h) => Some(h),
                Err(e) => {
                    let _ = std::fs::remove_file(&mic_path);
                    warn(&audio_warning("microphone", &e));
                    None
                }
            };
            let level = level.filter(|_| handle.is_some());
            poll_until_stopped(&stop, &slot, &level, || {
                if let Some(h) = &handle {
                    h.keep_up();
                }
            });
            if let Some(h) = handle {
                let _ = h.stop();
            }
        })
        .ok()
}

pub fn spawn_system_thread(
    loopback: Option<(cpal::Device, cpal::SupportedStreamConfig)>,
    system_path: String,
    stop: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    time: TrackClock,
    warn: Notify,
    level: Option<Level>,
) -> Option<JoinHandle<()>> {
    std::thread::Builder::new()
        .name("system-audio".into())
        .spawn(move || {
            let slot = Arc::new(LevelSlot::new());
            let handle = match SystemAudio::loopback(
                loopback,
                &system_path,
                paused,
                time,
                Some(slot.clone()),
                warn.clone(),
            ) {
                Ok(h) => Some(h),
                Err(e) => {
                    let _ = std::fs::remove_file(&system_path);
                    warn(&audio_warning("system", &e));
                    None
                }
            };
            let level = level.filter(|_| handle.is_some());
            poll_until_stopped(&stop, &slot, &level, || {
                if let Some(h) = &handle {
                    h.keep_up();
                }
            });
            if let Some(h) = handle {
                let _ = h.stop();
            }
        })
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_warning_names_the_input_and_carries_the_cause() {
        let msg = audio_warning("microphone", &"device in use by another app");
        assert!(msg.contains("microphone"), "{msg}");
        assert!(msg.contains("device in use by another app"), "{msg}");
    }
}
