use super::finish::Finish;
use super::own::Stuff;
use super::usual;
use crate::edit::made::all_of_it;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Case {
    #[default]
    Typed,
    Upper,
    Lower,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Left,
    #[default]
    Middle,
    Right,
}

// The letters. `font` is rounded, classic, typewriter or poster. `size` is the height of a letter's square in
// parts of the picture's short side. The rounded ones are cut to measure: any `weight` from 1 to 1000, a
// `width` from 25 to 151 percent, a `slant` of up to 10 degrees, and ends that are `round` from 0 to 1.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Face {
    pub font: String,
    pub weight: u16,
    pub width: f32,
    pub slant: f32,
    pub round: f32,
    pub size: f32,
    pub space: f32,
    pub leap: f32,
    pub case: Case,
    pub side: Side,
    // Every line gets as large as the width allows.
    pub fill: bool,
    // Every line gets letters just wide enough to be as long as the others.
    pub block: bool,
    // While letters grow wider or heavier their line stays as long as it is: the others make room.
    pub steady: bool,
}

impl Default for Face {
    fn default() -> Self {
        Face {
            font: "rounded".into(),
            weight: 700,
            width: 100.0,
            slant: 0.0,
            round: 0.0,
            size: 0.13,
            space: -0.02,
            leap: 1.1,
            case: Case::Typed,
            side: Side::Middle,
            fill: false,
            block: false,
            steady: false,
        }
    }
}

// What a run of colours is laid over.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Over {
    #[default]
    All,
    Line,
    Word,
    Letter,
}

// How the letters are filled: one colour, or up to four along `angle` that travel with `flow` rounds a
// second. `rim`, `shadow`, `glow` and `deep` go from 0 to 1. `finish` belongs to the style and is always on.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Ink {
    pub tones: Vec<String>,
    // How much of the finished letters can be seen, with their shadow, glow and plate, and how bright they are:
    // 1 is as usual, up to 2.
    #[serde(skip_serializing_if = "all_of_it")]
    pub alpha: f32,
    #[serde(skip_serializing_if = "all_of_it")]
    pub light: f32,
    pub angle: f32,
    pub over: Over,
    pub flow: f32,
    pub rim: f32,
    pub rim_tone: Option<String>,
    pub hollow: bool,
    pub shadow: f32,
    pub glow: f32,
    pub glow_tone: Option<String>,
    pub deep: f32,
    pub deep_tone: Option<String>,
    pub shine: f32,
    pub finish: Vec<Finish>,
    #[serde(skip_serializing_if = "usual")]
    pub stuff: Stuff,
}

pub const WHITE: &str = "#fbfaf7";

impl Default for Ink {
    fn default() -> Self {
        Ink {
            tones: vec![WHITE.into()],
            alpha: 1.0,
            light: 1.0,
            angle: 90.0,
            over: Over::All,
            flow: 0.0,
            rim: 0.0,
            rim_tone: None,
            hollow: false,
            shadow: 0.5,
            glow: 0.0,
            glow_tone: None,
            deep: 0.0,
            deep_tone: None,
            shine: 0.0,
            finish: Vec::new(),
            stuff: Stuff::default(),
        }
    }
}

// What is different about words in *stars*. What is missing stays as in the rest.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Accent {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tones: Vec<String>,
    #[serde(skip_serializing_if = "usual")]
    pub font: Option<String>,
    #[serde(skip_serializing_if = "usual")]
    pub weight: Option<u16>,
    #[serde(skip_serializing_if = "usual")]
    pub width: Option<f32>,
    #[serde(skip_serializing_if = "usual")]
    pub slant: Option<f32>,
    #[serde(skip_serializing_if = "usual")]
    pub hollow: Option<bool>,
    #[serde(skip_serializing_if = "usual")]
    pub stuff: Option<Stuff>,
    pub size: f32,
}

impl Default for Accent {
    fn default() -> Self {
        Accent {
            tones: Vec::new(),
            font: None,
            weight: None,
            width: None,
            slant: None,
            hollow: None,
            stuff: None,
            size: 1.0,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Plate {
    #[default]
    None,
    All,
    Line,
    Word,
    // Only behind the words in stars: a marker, or a line below them.
    Accent,
    Under,
    // An upright line beside all of it.
    Side,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Back {
    pub kind: Plate,
    pub tone: String,
    pub alpha: f32,
    pub round: f32,
    pub pad: f32,
}

impl Default for Back {
    fn default() -> Self {
        Back {
            kind: Plate::None,
            tone: "#0e1a2f".into(),
            alpha: 0.9,
            round: 0.3,
            pad: 0.3,
        }
    }
}
