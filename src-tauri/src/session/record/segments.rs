use crate::domain::time::Clock;
use crate::ports::capture::{OnSize, TargetId};
use crate::session::record::pause_totals::PauseTotals;
use crate::session::sync::{DisplaySwitch, Segment};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Default, Clone, Debug)]
pub struct SegmentLog {
    pub mic: Vec<Segment>,
    pub mic_heard: Vec<Arc<AtomicU64>>,
    pub webcam: Vec<Segment>,
    pub displays: Vec<DisplaySwitch>,
}

pub type SharedSegments = Arc<Mutex<SegmentLog>>;

pub fn log_sizes(log: SharedSegments, target: TargetId, switched_ms: Option<u64>) -> OnSize {
    let mut first = true;
    Box::new(move |at_ms, w, h| {
        let mut log = log.lock().unwrap_or_else(|e| e.into_inner());
        if !std::mem::take(&mut first) {
            log.displays.push(DisplaySwitch {
                at_ms,
                target_id: target.to_string(),
                w,
                h,
            });
        } else if let Some(at) = switched_ms {
            log.set_display_size(at, w, h);
        }
    })
}

pub fn shared() -> SharedSegments {
    Arc::new(Mutex::new(SegmentLog::default()))
}

impl SegmentLog {
    pub fn settle_mic(&mut self) {
        for (s, heard) in self.mic.iter_mut().zip(&self.mic_heard) {
            let ms = heard.load(Ordering::SeqCst);
            if ms > 0 {
                s.start_ms = ms;
            }
        }
    }

    pub fn set_display_size(&mut self, at_ms: u64, w: u32, h: u32) {
        if let Some(d) = self.displays.iter_mut().rev().find(|d| d.at_ms == at_ms) {
            d.w = w;
            d.h = h;
        }
    }
}

pub fn recording_ms(clock: &dyn Clock, totals: &PauseTotals) -> u64 {
    totals.stamp_ms(clock.now_ms())
}

pub fn next_name(stem: &str, ext: &str, extra_so_far: usize) -> String {
    format!("{stem}_{}.{ext}", extra_so_far + 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extra_segments_count_from_two() {
        assert_eq!(next_name("mic", "wav", 0), "mic_2.wav");
        assert_eq!(next_name("webcam", "webm", 2), "webcam_4.webm");
    }

    #[test]
    fn a_window_resized_during_the_take_is_logged_and_its_first_size_is_not() {
        let log = shared();
        let mut tell = log_sizes(log.clone(), TargetId::Window(7), None);
        tell(0, 800, 600);
        assert!(log.lock().unwrap().displays.is_empty());
        tell(4200, 1000, 600);
        let seen = log.lock().unwrap().displays.clone();
        assert_eq!(seen.len(), 1);
        assert_eq!((seen[0].at_ms, seen[0].w, seen[0].h), (4200, 1000, 600));
        assert_eq!(seen[0].target_id, "window:0x7");
    }

    #[test]
    fn a_switch_learns_its_real_size_from_the_first_picture() {
        let log = shared();
        log.lock().unwrap().displays.push(DisplaySwitch {
            at_ms: 900,
            target_id: "window:0x7".into(),
            w: 0,
            h: 0,
        });
        let mut tell = log_sizes(log.clone(), TargetId::Window(7), Some(900));
        tell(950, 640, 480);
        tell(3000, 700, 480);
        let seen = log.lock().unwrap().displays.clone();
        let sizes: Vec<_> = seen.iter().map(|d| (d.at_ms, d.w, d.h)).collect();
        assert_eq!(sizes, [(900, 640, 480), (3000, 700, 480)]);
    }

    #[test]
    fn a_switched_mic_starts_when_it_was_first_heard_not_when_it_was_picked() {
        let mut log = SegmentLog::default();
        for (n, heard) in [(2, 5320), (3, 0)] {
            log.mic.push(Segment {
                path: format!("mic_{n}.wav"),
                start_ms: 5000,
            });
            log.mic_heard.push(Arc::new(AtomicU64::new(heard)));
        }
        log.settle_mic();
        assert_eq!((log.mic[0].start_ms, log.mic[1].start_ms), (5320, 5000));
    }

    #[test]
    fn a_display_switch_takes_its_capture_s_first_frame_size() {
        let mut log = SegmentLog::default();
        log.displays.push(DisplaySwitch {
            at_ms: 1000,
            target_id: "display:1".into(),
            w: 1280,
            h: 800,
        });
        log.displays.push(DisplaySwitch {
            at_ms: 8091,
            target_id: "window:0x1".into(),
            w: 974,
            h: 1087,
        });
        log.set_display_size(8091, 960, 1080);
        log.set_display_size(5, 1, 1);
        assert_eq!((log.displays[0].w, log.displays[0].h), (1280, 800));
        assert_eq!((log.displays[1].w, log.displays[1].h), (960, 1080));
    }

    #[test]
    fn the_log_starts_empty_and_is_shared() {
        let a = shared();
        let b = a.clone();
        b.lock().unwrap().mic.push(Segment {
            path: "mic_2.wav".into(),
            start_ms: 10,
        });
        assert_eq!(a.lock().unwrap().mic.len(), 1);
        assert!(a.lock().unwrap().webcam.is_empty());
    }
}
