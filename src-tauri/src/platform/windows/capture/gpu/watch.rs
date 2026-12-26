use crate::session::record::Notify;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::sync::Arc;
use std::time::Duration;

const POLL: Duration = Duration::from_millis(500);

pub const ENCODER_STUCK: &str =
    "The video file can no longer be written. Check that the disk is not full.";

pub struct SendWatch {
    seq: AtomicU64,
    stuck: AtomicBool,
    stuck_polls: u32,
    give_up_polls: u32,
}

impl Default for SendWatch {
    fn default() -> Self {
        Self {
            seq: AtomicU64::new(0),
            stuck: AtomicBool::new(false),
            stuck_polls: 16,
            give_up_polls: 40,
        }
    }
}

pub struct Sending<'a>(&'a SendWatch);

impl Drop for Sending<'_> {
    fn drop(&mut self) {
        self.0.seq.fetch_add(1, Ordering::SeqCst);
    }
}

impl SendWatch {
    #[cfg(test)]
    pub fn hasty() -> Self {
        Self {
            stuck_polls: 3,
            give_up_polls: 6,
            ..Self::default()
        }
    }

    // INVARIANT: an odd `seq` means a send is in progress, so every caller holds the `Cap` lock.
    pub fn sending(&self) -> Sending<'_> {
        self.seq.fetch_add(1, Ordering::SeqCst);
        Sending(self)
    }

    pub fn is_stuck(&self) -> bool {
        self.stuck.load(Ordering::SeqCst)
    }
}

pub fn every(gap: Duration, mut again: impl FnMut() -> bool + Send + 'static) {
    std::thread::spawn(move || loop {
        std::thread::sleep(gap);
        if !again() {
            return;
        }
    });
}

pub fn guard(watch: &Arc<SendWatch>, ended: Notify) {
    let watch = Arc::downgrade(watch);
    let (mut last, mut same) = (0, 0);
    every(POLL, move || {
        let Some(w) = watch.upgrade() else {
            return false;
        };
        let seq = w.seq.load(Ordering::SeqCst);
        same = if seq % 2 == 1 && seq == last {
            same + 1
        } else {
            0
        };
        last = seq;
        if same < w.stuck_polls {
            return true;
        }
        w.stuck.store(true, Ordering::SeqCst);
        ended(ENCODER_STUCK);
        false
    });
}

pub fn finish_or_give_up(
    video: &Path,
    watch: &SendWatch,
    finish: impl FnOnce() -> Option<String> + Send + 'static,
) -> Option<String> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let _ = tx.send(finish());
    });
    let progress = || {
        let len = std::fs::metadata(video).map(|m| m.len()).unwrap_or(0);
        (watch.seq.load(Ordering::SeqCst), len)
    };
    let (mut last, mut same) = (progress(), 0);
    loop {
        match rx.recv_timeout(POLL) {
            Ok(error) => return error,
            Err(RecvTimeoutError::Disconnected) => {
                return Some("the video encoder crashed".into());
            }
            Err(RecvTimeoutError::Timeout) => {}
        }
        let now = progress();
        same = if now == last { same + 1 } else { 0 };
        last = now;
        if watch.is_stuck() || same >= watch.give_up_polls {
            return Some(ENCODER_STUCK.into());
        }
    }
}
