pub mod clock;
pub mod shape;

use serde::{Deserialize, Serialize};

// What a stretch of music does in the film.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Part {
    Intro,
    Build,
    Main,
    Break,
    End,
}

// One bar: when it starts, how many beats it has and how long each is. `fill` leads into something louder.
#[derive(Clone, Debug, PartialEq)]
pub struct Bar {
    pub at: f32,
    pub beat: f32,
    pub beats: f32,
    pub part: Part,
    pub energy: f32,
    // A new stretch begins here.
    pub first: bool,
    pub fill: bool,
    pub hit: bool,
    // How many bars into its stretch.
    pub into: usize,
    // The last bar of a phrase of four.
    pub turn: bool,
}

impl Bar {
    pub fn time(&self, beats: f32) -> f32 {
        self.at + beats * self.beat
    }

    pub fn end(&self) -> f32 {
        self.time(self.beats)
    }
}

// The whole way of a piece. At `end` the last chord is struck, and what is left until `secs` is its ringing.
#[derive(Clone, Debug, PartialEq)]
pub struct Way {
    pub bars: Vec<Bar>,
    pub end: f32,
    pub secs: f32,
    // Moments that are struck although no bar begins there.
    pub loose: Vec<f32>,
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;
