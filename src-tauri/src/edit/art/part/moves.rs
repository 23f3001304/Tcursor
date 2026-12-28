use crate::edit::art::usual;
use crate::edit::art::when::When;
use crate::edit::words::motion::Ease;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum How {
    None,
    #[default]
    Fade,
    Up,
    Down,
    Left,
    Right,
    Grow,
    Pop,
    // Its lines are drawn, its bars rise, its words count.
    Draw,
    // It is uncovered from the left to the right, or out of its lower edge.
    Wipe,
    Rise,
    Spin,
    Flip,
    // Out of a blur, and letter after letter.
    Soft,
    Type,
    // It goes on from the place that a part of the drawing before had at its end, or from the recorded window.
    Carry,
}

// How a part comes in or leaves. `at` is when it sets off: seconds after the start, or before the end for
// leaving. With `each` the parts inside of it, or its copies, follow one another by so many seconds. `part` is the
// part of the drawing before that it carries on, or @screen; without it that is the one of the same name.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Move {
    pub how: How,
    #[serde(skip_serializing_if = "usual")]
    pub part: String,
    pub at: When,
    pub secs: f32,
    #[serde(skip_serializing_if = "usual")]
    pub ease: Option<Ease>,
    #[serde(skip_serializing_if = "usual")]
    pub each: f32,
    // How far it comes from, in units of the sheet.
    #[serde(skip_serializing_if = "usual")]
    pub far: Option<f32>,
}

impl Default for Move {
    fn default() -> Self {
        Move {
            how: How::Fade,
            part: String::new(),
            at: When::default(),
            secs: 0.5,
            ease: None,
            each: 0.0,
            far: None,
        }
    }
}

impl Move {
    pub fn tidy(&mut self) {
        let within = |v: f32, hi: f32| if v.is_finite() { v.clamp(0.0, hi) } else { 0.0 };
        self.at.tidy(0.0, 600.0);
        self.secs = within(self.secs, 60.0);
        self.each = within(self.each, 10.0);
        self.far = self.far.filter(|v| v.is_finite());
    }
}
