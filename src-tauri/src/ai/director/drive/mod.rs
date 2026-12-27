use crate::ai::director::draft::workspace::Workspace;
use crate::ai::error::AiError;
use crate::ai::plan::schema::AiAsk;
use std::sync::atomic::{AtomicBool, Ordering};

pub mod claude;
pub mod cli;
pub mod mcp;

// One request of the user, on its way through whichever AI they chose.
pub struct Job<'a> {
    pub ask: &'a AiAsk,
    pub ws: &'a mut Workspace,
    // A line in plain words for the user: what is being done right now.
    pub tell: &'a dyn Fn(&str),
    pub stop: &'a AtomicBool,
}

impl Job<'_> {
    pub fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }
}

// An AI that works on the draft with the director's tools until it is ready. What it made is in the
// workspace afterwards, also when it ends with an error.
pub trait Driver {
    fn direct(&self, job: &mut Job) -> Result<(), AiError>;
}
