use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub const STOPPED: &str = "Stopped.";

// What is being done right now, and how much of all of it is done, from 0 to 1.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Now {
    pub line: String,
    pub part: f32,
}

// How somebody follows a demo while it is made, and ends it.
#[derive(Clone)]
pub struct Watch {
    tell: Arc<dyn Fn(Now) + Send + Sync>,
    stop: Arc<AtomicBool>,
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
        Self {
            span: [a, b],
            ..self.clone()
        }
    }

    pub fn check(&self) -> Result<(), String> {
        match self.stop.load(Ordering::Relaxed) {
            true => Err(STOPPED.into()),
            false => Ok(()),
        }
    }
}
