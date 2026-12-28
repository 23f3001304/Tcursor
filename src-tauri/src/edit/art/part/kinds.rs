use crate::edit::art::num::Num;
use crate::edit::art::row::Row;
use crate::edit::art::usual;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    #[default]
    Group,
    Box,
    Oval,
    // Straight pieces through `points`.
    Line,
    // Any outline, as the `d` of an SVG path.
    Path,
    // A line from one part to another that follows both of them.
    Link,
    Words,
    Icon,
    Picture,
    // A whole drawing of its own in its box, with its own tables, colours and camera: `art`.
    Graphic,
    Chart,
    // A room with things in it, seen as a camera sees them: its parts are bodies and not flat.
    Stage,
    // A body that no flat part stands for, by its `shape`.
    Solid,
    // Dots or lines that repeat for as far as anybody can see, or within its box.
    Paper,
}

// What repeats on it, once in every `size` units.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Paper {
    #[default]
    Dots,
    Grid,
    Lines,
    Crosses,
}

// A colour, or up to four along `turn` degrees: 0 leads to the right, 90 down. With `at` it is one colour, picked from
// them by a number from 0 to 1.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum Fill {
    One(String),
    Many(Shades),
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Shades {
    pub tones: Vec<String>,
    pub turn: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<Num>,
}

impl Default for Shades {
    fn default() -> Self {
        Shades {
            tones: Vec::new(),
            turn: 90.0,
            at: None,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Tip {
    #[default]
    None,
    Arrow,
    Dot,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    #[default]
    Straight,
    Curve,
    Corner,
}

// How copies lie next to each other.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Lay {
    #[default]
    Across,
    Down,
    Grid,
    Ring,
    // All in one place, for formulas with `i`.
    Still,
}

// The part again and again: `n` times, or once for each row of the table `data`. With `units` a row has a copy for every
// so many of its value, so that 12 stands there as twelve.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Many {
    pub n: u32,
    #[serde(skip_serializing_if = "usual")]
    pub data: String,
    #[serde(skip_serializing_if = "usual")]
    pub units: f32,
    // What the colour "row" is where a row has none of its own.
    #[serde(skip_serializing_if = "usual")]
    pub tone: String,
    pub lay: Lay,
    pub gap: f32,
    // How many stand next to each other in a grid.
    pub across: u32,
    // How far from the middle they stand in a ring.
    #[serde(skip_serializing_if = "usual")]
    pub far: f32,
}

impl Default for Many {
    fn default() -> Self {
        Many {
            n: 3,
            data: String::new(),
            units: 0.0,
            tone: String::new(),
            lay: Lay::Across,
            gap: 24.0,
            across: 4,
            far: 0.0,
        }
    }
}

pub const MAX_COPIES: u32 = 2400;

impl Many {
    // How many copies there are of each of these rows.
    pub fn each(&self, row: &Row) -> usize {
        match self.units > 0.0 {
            true => (row.value.max(0.0) / self.units).round() as usize,
            false => 1,
        }
    }

    // How many there are of all of them.
    pub fn count(&self, rows: &[Row]) -> usize {
        match rows.is_empty() {
            true => self.n as usize,
            false => rows.iter().map(|r| self.each(r)).sum(),
        }
    }
}
