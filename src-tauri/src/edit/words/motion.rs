use super::usual;
use serde::{Deserialize, Serialize};

fn one(v: &f32) -> bool {
    *v == 1.0
}

// How far a letter is from where it rests. Distances are in letter heights, y down and z towards the
// viewer; `turn` spins it like a wheel, `flip` over its top, `spin` around its side, in degrees.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Pose {
    #[serde(skip_serializing_if = "usual")]
    pub x: f32,
    #[serde(skip_serializing_if = "usual")]
    pub y: f32,
    #[serde(skip_serializing_if = "usual")]
    pub z: f32,
    #[serde(skip_serializing_if = "usual")]
    pub turn: f32,
    #[serde(skip_serializing_if = "usual")]
    pub flip: f32,
    #[serde(skip_serializing_if = "usual")]
    pub spin: f32,
    #[serde(skip_serializing_if = "one")]
    pub size: f32,
    #[serde(skip_serializing_if = "one")]
    pub wide: f32,
    #[serde(skip_serializing_if = "one")]
    pub tall: f32,
    #[serde(skip_serializing_if = "usual")]
    pub slant: f32,
    #[serde(skip_serializing_if = "one")]
    pub alpha: f32,
    #[serde(skip_serializing_if = "usual")]
    pub blur: f32,
    #[serde(skip_serializing_if = "usual")]
    pub bold: f32,
    // Added to the letters' own weight and width while the line makes room for them.
    #[serde(skip_serializing_if = "usual")]
    pub weight: f32,
    #[serde(skip_serializing_if = "usual")]
    pub width: f32,
    // How far the letters move away from the middle of the text, in letter heights per letter.
    #[serde(skip_serializing_if = "usual")]
    pub apart: f32,
    // How much of its place in the line a letter takes: with 0 its neighbours close up.
    #[serde(skip_serializing_if = "one")]
    pub room: f32,
    // Eaten away in grains, from 0 to 1.
    #[serde(skip_serializing_if = "usual")]
    pub dust: f32,
    // How many letters show a wrong sign, from 0 to 1.
    #[serde(skip_serializing_if = "usual")]
    pub wrong: f32,
    #[serde(skip_serializing_if = "usual")]
    pub tone: Option<String>,
    // How much chance there is in the distances and turns, from 0 to 1.
    #[serde(skip_serializing_if = "usual")]
    pub chance: f32,
    // The letter only shows inside its own line, as if it came out of a slot.
    #[serde(skip_serializing_if = "usual")]
    pub slot: bool,
}

impl Default for Pose {
    fn default() -> Self {
        Pose {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            turn: 0.0,
            flip: 0.0,
            spin: 0.0,
            size: 1.0,
            wide: 1.0,
            tall: 1.0,
            slant: 0.0,
            alpha: 1.0,
            blur: 0.0,
            bold: 0.0,
            weight: 0.0,
            width: 0.0,
            apart: 0.0,
            room: 1.0,
            dust: 0.0,
            wrong: 0.0,
            tone: None,
            chance: 0.0,
            slot: false,
        }
    }
}

// What moves as one.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum By {
    #[default]
    Letter,
    Word,
    Line,
    All,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Order {
    #[default]
    First,
    Last,
    Middle,
    Edges,
    Chance,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Ease {
    #[default]
    Smooth,
    Even,
    In,
    Out,
    Snap,
    Over,
    Spring,
    Bounce,
    Ticks,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    #[default]
    All,
    Accent,
    Rest,
    Odd,
    Even,
}

// Who a step or a wave is for: a kind of words, words by their number, the first one being 0, or those that say
// one of these, whatever stands around them.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum Who {
    Part(Part),
    Words(Vec<u32>),
    Says(Vec<String>),
}

impl Default for Who {
    fn default() -> Self {
        Who::Part(Part::All)
    }
}

// The point a letter turns around and grows from.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Around {
    #[default]
    Middle,
    Top,
    Bottom,
    Left,
    Right,
}

// A movement to a pose. It starts `at` seconds after the start, or with `end` it is over `at` seconds
// before the end. Each part takes `secs`, and the last one sets off `spread` seconds after the first.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Step {
    pub at: f32,
    #[serde(skip_serializing_if = "usual")]
    pub end: bool,
    pub secs: f32,
    pub spread: f32,
    #[serde(skip_serializing_if = "usual")]
    pub to: Pose,
    #[serde(skip_serializing_if = "usual")]
    pub by: By,
    #[serde(skip_serializing_if = "usual")]
    pub order: Order,
    #[serde(skip_serializing_if = "usual")]
    pub ease: Ease,
    #[serde(skip_serializing_if = "usual")]
    pub who: Who,
    #[serde(skip_serializing_if = "usual")]
    pub around: Around,
}

impl Default for Step {
    fn default() -> Self {
        Step {
            at: 0.0,
            end: false,
            secs: 0.6,
            spread: 0.3,
            to: Pose::default(),
            by: By::Letter,
            order: Order::First,
            ease: Ease::Smooth,
            who: Who::default(),
            around: Around::Middle,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum What {
    X,
    #[default]
    Y,
    Z,
    Turn,
    Flip,
    Spin,
    Size,
    Wide,
    Tall,
    Slant,
    Alpha,
    Blur,
    Bold,
    Apart,
    Weight,
    Width,
    Room,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    #[default]
    Sway,
    Beat,
    Hop,
    Shake,
    Drift,
    Round,
}

// A movement that goes on for as long as the text stands: `much` to each side (in the unit of what it
// moves), once every `secs`, each part `lag` rounds behind the one before.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Wave {
    pub what: What,
    pub much: f32,
    pub secs: f32,
    pub lag: f32,
    #[serde(skip_serializing_if = "usual")]
    pub shape: Shape,
    #[serde(skip_serializing_if = "usual")]
    pub by: By,
    #[serde(skip_serializing_if = "usual")]
    pub who: Who,
    #[serde(skip_serializing_if = "usual")]
    pub around: Around,
}

impl Default for Wave {
    fn default() -> Self {
        Wave {
            what: What::Y,
            much: 0.12,
            secs: 2.0,
            lag: 0.08,
            shape: Shape::Sway,
            by: By::Letter,
            who: Who::default(),
            around: Around::Middle,
        }
    }
}
