use super::frames::Cap;
use super::pool::Picture;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

pub const BEAT: Duration = Duration::from_millis(500);

pub struct Held {
    pub picture: Arc<Picture>,
    pub sent_ms: u64,
}

impl Cap {
    pub(super) fn hold(&mut self) -> anyhow::Result<()> {
        let alive = unsafe { self.gfx.device.GetDeviceRemovedReason() }.is_ok();
        let Some(held) = self.held.as_ref().filter(|_| alive) else {
            return Ok(());
        };
        let picture = held.picture.clone();
        let Some(tick) = self.pause_clock.tick(self.clock.now_ms(), false) else {
            return Ok(());
        };
        self.send(picture, tick)
    }

    pub(super) fn beat(&mut self) -> bool {
        if self.done {
            return false;
        }
        let now = self.totals.stamp_ms(self.clock.now_ms());
        let still = self
            .held
            .as_ref()
            .is_some_and(|h| now >= h.sent_ms + BEAT.as_millis() as u64);
        if still && !self.paused.load(Ordering::SeqCst) {
            if let Err(e) = self.hold() {
                self.fail(&e);
            }
        }
        !self.done
    }

    pub(super) fn fail(&mut self, e: &anyhow::Error) {
        self.done = true;
        if self.watch.is_stuck() {
            return;
        }
        (self.ended)(&format!(
            "The video recording stopped ({e}). It was saved up to that point."
        ));
    }

    pub(super) fn close(&mut self) -> Option<String> {
        if !self.done {
            if let Err(e) = self.hold() {
                eprintln!("[capture] the last frame could not be held: {e:#}");
            }
        }
        self.done = true;
        if let Some(Err(e)) = self.encoder.take().map(|e| e.finish()) {
            self.failure = Some(format!("gpu encode finalize: {e}"));
        }
        self.failure.clone()
    }
}
