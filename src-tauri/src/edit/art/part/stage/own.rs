use super::super::super::num::{Num, FAR};
use super::super::super::usual;
use super::{none, Bound};
use serde::{Deserialize, Serialize};

// How a part of a model is moved out of its place, around its own middle.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Joint {
    #[serde(skip_serializing_if = "none")]
    pub x: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub y: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub z: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub turn: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub tip: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub flip: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub scale: Option<Num>,
}

impl Joint {
    pub fn numbers(&mut self) -> Vec<Bound<'_>> {
        vec![
            ("joints.x", &mut self.x, -FAR, FAR),
            ("joints.y", &mut self.y, -FAR, FAR),
            ("joints.z", &mut self.z, -FAR, FAR),
            ("joints.turn", &mut self.turn, -FAR, FAR),
            ("joints.tip", &mut self.tip, -FAR, FAR),
            ("joints.flip", &mut self.flip, -FAR, FAR),
            ("joints.scale", &mut self.scale, 0.0, 100.0),
        ]
    }
}

// What is taken away, counted from the middle of the part: all that lies to the right of `x`, over `y` and before
// `z`. Of several only the corner goes where all of them meet. `turn` and `tip` turn the cut in the part. What it
// opens has the colour `fill`, or that of each thing. Without any place it leaves a part whole that lies in one
// that is cut.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Cut {
    #[serde(skip_serializing_if = "none")]
    pub x: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub y: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub z: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub turn: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub tip: Option<Num>,
    #[serde(skip_serializing_if = "usual")]
    pub fill: String,
}

impl Cut {
    pub fn numbers(&mut self) -> Vec<Bound<'_>> {
        vec![
            ("cut.x", &mut self.x, -FAR, FAR),
            ("cut.y", &mut self.y, -FAR, FAR),
            ("cut.z", &mut self.z, -FAR, FAR),
            ("cut.turn", &mut self.turn, -FAR, FAR),
            ("cut.tip", &mut self.tip, -FAR, FAR),
        ]
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Axis {
    X,
    #[default]
    Y,
    Z,
}

// How far the parts of a group or of a model are moved away from each other along `axis`: `much` goes from 0 to 1,
// and at 1 there are `gap` units between them.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Apart {
    #[serde(skip_serializing_if = "none")]
    pub much: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub gap: Option<Num>,
    #[serde(skip_serializing_if = "usual")]
    pub axis: Axis,
}

impl Apart {
    pub fn numbers(&mut self) -> Vec<Bound<'_>> {
        vec![
            ("apart.much", &mut self.much, 0.0, 1.0),
            ("apart.gap", &mut self.gap, -FAR, FAR),
        ]
    }
}

// The spot that a flat part holds on to: the middle of what has the id `to`, or x, y, z units from it. The part's
// own place counts from there. A `line` of that colour goes to the spot, `thick` units wide. Words can lie on a
// `plate` of a colour, which is as large as they are.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Pin {
    #[serde(skip_serializing_if = "usual")]
    pub to: String,
    #[serde(skip_serializing_if = "none")]
    pub x: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub y: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub z: Option<Num>,
    #[serde(skip_serializing_if = "usual")]
    pub line: String,
    #[serde(skip_serializing_if = "none")]
    pub thick: Option<Num>,
    #[serde(skip_serializing_if = "usual")]
    pub plate: String,
}

impl Pin {
    pub fn numbers(&mut self) -> Vec<Bound<'_>> {
        vec![
            ("pin.x", &mut self.x, -FAR, FAR),
            ("pin.y", &mut self.y, -FAR, FAR),
            ("pin.z", &mut self.z, -FAR, FAR),
            ("pin.thick", &mut self.thick, 0.0, 200.0),
        ]
    }
}

// `secs` is how long one of them takes for the whole way, `loose` how unevenly they follow each other, 0 to 1, and
// `wide` how far beside the line they go.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Stream {
    #[serde(skip_serializing_if = "none")]
    pub secs: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub loose: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub wide: Option<Num>,
}

impl Stream {
    pub fn numbers(&mut self) -> Vec<Bound<'_>> {
        vec![
            ("stream.secs", &mut self.secs, 0.2, 1000.0),
            ("stream.loose", &mut self.loose, 0.0, 1.0),
            ("stream.wide", &mut self.wide, 0.0, FAR),
        ]
    }
}
