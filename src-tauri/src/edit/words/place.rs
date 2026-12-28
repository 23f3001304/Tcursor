use super::usual;
use crate::edit::made::all_of_it;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Path {
    #[default]
    Straight,
    Arc,
    Circle,
    Wave,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Hold {
    // Stands still over the picture.
    #[default]
    Picture,
    // Lies on the window and moves with it when the picture zooms.
    Window,
}

// Where the text stands. `at` is its middle and `wide` the most it may take of the width, in parts of the
// picture. `turn` and `lean` (over its top, around its side) are degrees; `bend` is how strong a path is.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(default)]
pub struct Spot {
    pub at: [f32; 2],
    pub wide: f32,
    pub turn: f32,
    pub lean: [f32; 2],
    pub path: Path,
    pub bend: f32,
    pub hold: Hold,
}

impl Default for Spot {
    fn default() -> Self {
        Spot {
            at: [0.5, 0.5],
            wide: 0.86,
            turn: 0.0,
            lean: [0.0, 0.0],
            path: Path::Straight,
            bend: 0.5,
            hold: Hold::Picture,
        }
    }
}

// Whether all of the text is there at once, or one word or line after the other in the same place.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Show {
    #[default]
    Together,
    Word,
    Line,
}

// What the picture does behind the text: gets darker, goes soft, steps back, all from 0 to 1. With `tone` it
// makes room for a ground of that colour, and `much` is how much of that there is. `light` is how strong the
// lamp over it is, from 0 to 1. Without it only the ground of a drawing's own set of colours is lit.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Behind {
    pub dark: f32,
    pub soft: f32,
    pub back: f32,
    #[serde(skip_serializing_if = "usual")]
    pub tone: Option<String>,
    #[serde(skip_serializing_if = "all_of_it")]
    pub much: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub light: Option<f32>,
}

impl Default for Behind {
    fn default() -> Self {
        Behind {
            dark: 0.0,
            soft: 0.0,
            back: 0.0,
            tone: None,
            much: 1.0,
            light: None,
        }
    }
}

impl Behind {
    // Whether nothing of the picture is left to see.
    pub fn hides(&self) -> bool {
        self.tone.is_some() && self.much > 0.999
    }
}
