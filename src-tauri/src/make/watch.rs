use crate::session::record::keep::claim::Claim;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

pub const STOPPED: &str = "Stopped.";
pub const RECORDING: &str =
    "Nothing is made while a recording runs. It would slow your computer down. Try again afterwards.";

const LOOK_EVERY: Duration = Duration::from_millis(500);
const LOOK_UP: Duration = Duration::from_millis(50);

// What is being done right now, and how much of all of it is done, from 0 to 1.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Now {
    pub line: String,
    pub part: f32,
}

type Tell = Arc<dyn Fn(Now) + Send + Sync>;

// How somebody follows work that takes a while, and ends it.
#[derive(Clone)]
pub struct Watch {
    tell: Tell,
    stop: Arc<AtomicBool>,
    recording: Arc<AtomicBool>,
    span: [f32; 2],
}

impl Default for Watch {
    fn default() -> Self {
        Self::new(|_| {}, Arc::default())
    }
}

impl Watch {
    pub fn new(tell: impl Fn(Now) + Send + Sync + 'static, stop: Arc<AtomicBool>) -> Self {
        Self {
            tell: Arc::new(tell),
            stop,
            recording: Arc::default(),
            span: [0.0, 1.0],
        }
    }

    pub fn say(&self, line: &str, part: f32) {
        let [a, b] = self.span;
        (self.tell)(Now {
            line: line.into(),
            part: a + (b - a) * part.clamp(0.0, 1.0),
        });
    }

    // For one part of the work, which counts only from `a` to `b` of the whole.
    pub fn within(&self, a: f32, b: f32) -> Self {
        let [from, to] = self.span;
        let at = |v: f32| from + (to - from) * v;
        Self {
            span: [at(a), at(b)],
            ..self.clone()
        }
    }

    // Why the work must end now, if it must.
    pub fn check(&self) -> Result<(), String> {
        if self.stop.load(Ordering::Relaxed) {
            return Err(STOPPED.into());
        }
        if self.recording.load(Ordering::Relaxed) {
            return Err(RECORDING.into());
        }
        Ok(())
    }

    // Looks for a take in `takes` for as long as the answer lives. One that begins ends the work.
    pub fn beside(&self, takes: PathBuf) -> Beside {
        let done = Arc::new(AtomicBool::new(false));
        let (over, seen) = (done.clone(), self.recording.clone());
        seen.store(Claim::running(&takes), Ordering::Relaxed);
        std::thread::spawn(move || {
            while !over.load(Ordering::Relaxed) {
                std::thread::sleep(LOOK_EVERY);
                if Claim::running(&takes) {
                    seen.store(true, Ordering::Relaxed);
                }
            }
        });
        Beside(done)
    }

    pub fn rest(&self, long: Duration) -> Result<(), String> {
        let end = std::time::Instant::now() + long;
        while std::time::Instant::now() < end {
            self.check()?;
            std::thread::sleep(LOOK_UP);
        }
        Ok(())
    }
}

pub struct Beside(Arc<AtomicBool>);

impl Drop for Beside {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}
