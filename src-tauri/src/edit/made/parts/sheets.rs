use super::Given;
use super::Stage::{Colour, Frame, Place};
use crate::edit::words::usual;
use serde::{Deserialize, Serialize};

// What is on the sheets: the window as it plays, the picture so far, the next clip in a cut, the stills
// that were picked, the words of the text the effect is on, or only the tones.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Of {
    #[default]
    Window,
    Picture,
    Next,
    Stills,
    Words,
    Tones,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Under {
    #[default]
    Picture,
    Next,
    Tone,
}

// Up to 400 sheets that bend, turn and fly in space, each with a grid of `cells`. `x`, `y`, `z` say where
// each corner is, from the middle, z away from the viewer; `pu`, `pv` which part of its picture lies
// there, from 0 to 1, and `wrap` lets that begin again beyond 1. For every point `red`, `green`, `blue`,
// `gain`, `lift`, `tone`, `paint` and `glow` work as they do for pixels, `show` leaves holes, `blur` is how
// soft. The camera: `turn_x` tips it over the top, `turn_y` around its side, `turn_z` like a wheel, in
// degrees; `move_x`, `move_y`, `move_z` move everything and `grow` scales it. `lit` is how much light and
// shade there is, `gloss` how much it shines, `shadow` how dark the shadow on the wall. `glass` lays the
// sheets over each other in their order, so that they can be seen through. `eye` is how wide the camera sees.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Sheets {
    #[serde(skip_serializing_if = "usual")]
    pub with: String,
    pub of: Of,
    #[serde(skip_serializing_if = "usual")]
    pub under: Under,
    pub many: u32,
    pub cells: [u32; 2],
    #[serde(skip_serializing_if = "usual")]
    pub wide: String,
    #[serde(skip_serializing_if = "usual")]
    pub high: String,
    #[serde(skip_serializing_if = "usual")]
    pub x: String,
    #[serde(skip_serializing_if = "usual")]
    pub y: String,
    #[serde(skip_serializing_if = "usual")]
    pub z: String,
    #[serde(skip_serializing_if = "usual")]
    pub pu: String,
    #[serde(skip_serializing_if = "usual")]
    pub pv: String,
    #[serde(skip_serializing_if = "usual")]
    pub wrap: bool,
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
    #[serde(skip_serializing_if = "usual")]
    pub blur: String,
    #[serde(skip_serializing_if = "usual")]
    pub turn_x: String,
    #[serde(skip_serializing_if = "usual")]
    pub turn_y: String,
    #[serde(skip_serializing_if = "usual")]
    pub turn_z: String,
    #[serde(skip_serializing_if = "usual")]
    pub move_x: String,
    #[serde(skip_serializing_if = "usual")]
    pub move_y: String,
    #[serde(skip_serializing_if = "usual")]
    pub move_z: String,
    #[serde(skip_serializing_if = "usual")]
    pub grow: String,
    #[serde(skip_serializing_if = "usual")]
    pub corner: String,
    #[serde(skip_serializing_if = "usual")]
    pub lit: String,
    #[serde(skip_serializing_if = "usual")]
    pub gloss: String,
    #[serde(skip_serializing_if = "usual")]
    pub shadow: String,
    #[serde(skip_serializing_if = "usual")]
    pub glass: bool,
    pub eye: f32,
}

impl Default for Sheets {
    fn default() -> Self {
        let none = String::new;
        Sheets {
            with: none(),
            of: Of::Window,
            under: Under::Picture,
            many: 1,
            cells: [1, 1],
            wide: none(),
            high: none(),
            x: none(),
            y: none(),
            z: none(),
            pu: none(),
            pv: none(),
            wrap: false,
            red: none(),
            green: none(),
            blue: none(),
            gain: none(),
            lift: none(),
            tone: none(),
            paint: none(),
            glow: none(),
            show: none(),
            blur: none(),
            turn_x: none(),
            turn_y: none(),
            turn_z: none(),
            move_x: none(),
            move_y: none(),
            move_z: none(),
            grow: none(),
            corner: none(),
            lit: none(),
            gloss: none(),
            shadow: none(),
            glass: false,
            eye: 30.0,
        }
    }
}

impl Sheets {
    pub fn places(&self) -> [Given<'_>; 5] {
        [
            ("x", &self.x, Place),
            ("y", &self.y, Place),
            ("z", &self.z, Place),
            ("pu", &self.pu, Place),
            ("pv", &self.pv, Place),
        ]
    }

    pub fn colours(&self) -> [Given<'_>; 10] {
        [
            ("blur", &self.blur, Place),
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

    // Worked out once for a frame, in the order `looks/made/values.rs` reads them.
    pub fn frame(&self) -> [Given<'_>; 13] {
        [
            ("wide", &self.wide, Frame),
            ("high", &self.high, Frame),
            ("turn_x", &self.turn_x, Frame),
            ("turn_y", &self.turn_y, Frame),
            ("turn_z", &self.turn_z, Frame),
            ("move_x", &self.move_x, Frame),
            ("move_y", &self.move_y, Frame),
            ("move_z", &self.move_z, Frame),
            ("grow", &self.grow, Frame),
            ("corner", &self.corner, Frame),
            ("lit", &self.lit, Frame),
            ("gloss", &self.gloss, Frame),
            ("shadow", &self.shadow, Frame),
        ]
    }

    pub fn corners(&self) -> u32 {
        self.cells[0] * self.cells[1] * 6
    }
}
