pub mod engine;
pub mod local;
mod look;
pub mod names;
pub mod pack;

pub use look::{locate, Found};

use crate::shoot::page::thing::Thing;
use crate::shoot::run::stage::View;
use crate::shoot::steps::Step;

// What somebody with eyes would do now, to get to what is to be shown.
#[derive(Clone, Debug, PartialEq)]
pub enum Next {
    Do(Step),
    // Everything has been shown.
    Done,
}

pub struct Ask<'a> {
    pub show: &'a str,
    // What was done so far, as lines.
    pub done: &'a [String],
    pub things: &'a [Thing],
}

// A model on this computer that looks at pictures. INVARIANT: it gives a point or a proposal. What may be
// done is decided elsewhere, by rules that no picture can change.
pub trait Eyes: Send {
    // Whether there is a model at all.
    fn see(&self) -> bool {
        true
    }

    // Where something is, from 0 to 1. `None` when it is not there.
    fn find(&mut self, view: &View, what: &str) -> Result<Option<[f32; 2]>, String>;

    fn next(&mut self, view: &View, ask: &Ask) -> Result<Next, String>;
}

// Without a model only the names that a page or a program gives its things are known.
pub struct Blind;

pub const NO_EYES: &str = "The eyes of TCursor are not on this computer yet, so it only finds what has a name. Write the steps yourself, with names that stand on the page.";

impl Eyes for Blind {
    fn see(&self) -> bool {
        false
    }

    fn find(&mut self, _: &View, _: &str) -> Result<Option<[f32; 2]>, String> {
        Ok(None)
    }

    fn next(&mut self, _: &View, _: &Ask) -> Result<Next, String> {
        Err(NO_EYES.into())
    }
}
