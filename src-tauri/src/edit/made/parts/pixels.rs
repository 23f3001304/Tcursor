use super::Given;
use super::Stage::{Colour, Frame, Place};
use crate::edit::words::usual;
use serde::{Deserialize, Serialize};

// What lies outside of the picture when a formula looks there.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Beyond {
    #[default]
    Stretch,
    Mirror,
    Repeat,
    Nothing,
}

// Works on every point of the picture. All texts are formulas; an empty one leaves things as they are.
// `with` are steps of its own that all of them may use, as in `a = fbm(x * 3, t); b = a * a`.
// `x`, `y`: where the picture for this point is taken from. `smear_x`, `smear_y`: blurred along a line
// this long. `split_x`, `split_y`: red and blue pulled apart by this much. `blur`: how soft. `high`: a
// surface like glass or water, whose slopes bend the picture by `bend` and catch the light by `shine`.
// Then the colours: `red`, `green`, `blue` each, `gain` times all of them, `lift` added to all.
// `paint` covers with one of the tones, `glow` adds light of it, and `tone` says which one, from 0 to 1.
// `ago`: from how many seconds back the picture is taken, up to `past` of the effect. `still`: 1 for the first of
// the moments of the look, 2 for the second, 0 for the picture itself. `daub`: how large the strokes of a brush are
// that lay the picture on. `clean` above 0.5 draws every pixel from four, for hard patterns that turn or move.
// `show`: how much of all this is seen. `next`: how much of the next clip is there, in a cut, and `x2`,
// `y2` where it is taken from.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Pixels {
    #[serde(skip_serializing_if = "usual")]
    pub with: String,
    // The words of the text this effect is on, instead of the picture.
    #[serde(skip_serializing_if = "usual")]
    pub words: bool,
    #[serde(skip_serializing_if = "usual")]
    pub beyond: Beyond,
    #[serde(skip_serializing_if = "usual")]
    pub x: String,
    #[serde(skip_serializing_if = "usual")]
    pub y: String,
    #[serde(skip_serializing_if = "usual")]
    pub x2: String,
    #[serde(skip_serializing_if = "usual")]
    pub y2: String,
    #[serde(skip_serializing_if = "usual")]
    pub next: String,
    #[serde(skip_serializing_if = "usual")]
    pub smear_x: String,
    #[serde(skip_serializing_if = "usual")]
    pub smear_y: String,
    #[serde(skip_serializing_if = "usual")]
    pub split_x: String,
    #[serde(skip_serializing_if = "usual")]
    pub split_y: String,
    #[serde(skip_serializing_if = "usual")]
    pub blur: String,
    #[serde(skip_serializing_if = "usual")]
    pub high: String,
    #[serde(skip_serializing_if = "usual")]
    pub bend: String,
    #[serde(skip_serializing_if = "usual")]
    pub shine: String,
    #[serde(skip_serializing_if = "usual")]
    pub ago: String,
    #[serde(skip_serializing_if = "usual")]
    pub still: String,
    #[serde(skip_serializing_if = "usual")]
    pub daub: String,
    #[serde(skip_serializing_if = "usual")]
    pub clean: String,
    #[serde(skip_serializing_if = "usual")]
    pub red: String,
    #[serde(skip_serializing_if = "usual")]
    pub green: String,
    #[serde(skip_serializing_if = "usual")]
    pub blue: String,
    #[serde(skip_serializing_if = "usual")]
    pub gain: String,
    #[serde(skip_serializing_if = "usual")]
    pub lift: String,
    #[serde(skip_serializing_if = "usual")]
    pub tone: String,
    #[serde(skip_serializing_if = "usual")]
    pub paint: String,
    #[serde(skip_serializing_if = "usual")]
    pub glow: String,
    #[serde(skip_serializing_if = "usual")]
    pub show: String,
}

impl Pixels {
    pub fn formulas(&self) -> [Given<'_>; 26] {
        [
            ("x", &self.x, Place),
            ("y", &self.y, Place),
            ("x2", &self.x2, Place),
            ("y2", &self.y2, Place),
            ("next", &self.next, Place),
            ("smear_x", &self.smear_x, Place),
            ("smear_y", &self.smear_y, Place),
            ("split_x", &self.split_x, Place),
            ("split_y", &self.split_y, Place),
            ("blur", &self.blur, Place),
            ("high", &self.high, Place),
            ("bend", &self.bend, Place),
            ("shine", &self.shine, Place),
            ("ago", &self.ago, Place),
            ("still", &self.still, Place),
            ("daub", &self.daub, Place),
            ("clean", &self.clean, Frame),
            ("red", &self.red, Colour),
            ("green", &self.green, Colour),
            ("blue", &self.blue, Colour),
            ("gain", &self.gain, Colour),
            ("lift", &self.lift, Colour),
            ("tone", &self.tone, Colour),
            ("paint", &self.paint, Colour),
            ("glow", &self.glow, Colour),
            ("show", &self.show, Colour),
        ]
    }
}
