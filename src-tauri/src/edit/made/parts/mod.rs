mod pixels;
mod sheets;

pub use pixels::{Beyond, Pixels};
use serde::{Deserialize, Serialize};
pub use sheets::{Of, Sheets, Under};

pub const MOST_SHEETS: u32 = 400;
pub const MOST_CELLS: u32 = 60_000;

// One step of an effect. Every step works on the picture that the one before it left.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Part {
    Pixels(Box<Pixels>),
    Sheets(Box<Sheets>),
}

// When a formula is worked out: for the place, before anything is seen, or for the colour, after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Frame,
    Place,
    Colour,
}

// A formula with the key it has in a part.
pub type Given<'a> = (&'static str, &'a str, Stage);
