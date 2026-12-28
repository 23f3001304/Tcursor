pub mod chart;
pub mod film;
pub mod kinds;
pub mod letters;
pub mod moves;
pub mod spot;
pub mod stage;

use super::num::Num;
use super::{usual, Art};
use crate::edit::words::ink::Side;
use chart::Plot;
use film::Shown;
use kinds::{Fill, Kind, Many, Paper, Tip, Way};
use letters::Letters;
use moves::Move;
use serde::{Deserialize, Serialize};
use spot::Spot;
use stage::Solid;

fn none<T>(v: &Option<T>) -> bool {
    v.is_none()
}

// One part of a drawing. It stands in a box: `x`, `y` is its top left corner and `w`, `h` its size, in units of
// the sheet or of the group it is in. A group's own parts count from the group's corner. What is missing is as
// usual for its kind, and every `Num` can move.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Part {
    #[serde(skip_serializing_if = "usual")]
    pub id: String,
    pub kind: Kind,
    #[serde(skip_serializing_if = "none")]
    pub x: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub y: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub w: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub h: Option<Num>,
    // Degrees: like a wheel, over its top, around its side. `about` is the point it turns around and grows
    // from, in the units its place is in; without it that is its own middle.
    #[serde(skip_serializing_if = "none")]
    pub turn: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub tip: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub flip: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub scale: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub alpha: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub about: Option<[f32; 2]>,
    // It rides along the line of the part with this id, from 0 to 1 of its way.
    #[serde(skip_serializing_if = "usual")]
    pub along: String,
    #[serde(skip_serializing_if = "none")]
    pub way: Option<Num>,

    #[serde(skip_serializing_if = "none")]
    pub fill: Option<Fill>,
    #[serde(skip_serializing_if = "usual")]
    pub line: String,
    #[serde(skip_serializing_if = "none")]
    pub thick: Option<Num>,
    // How long the dashes and the gaps between them are.
    #[serde(skip_serializing_if = "none")]
    pub dash: Option<[f32; 2]>,
    #[serde(skip_serializing_if = "none")]
    pub round: Option<Num>,
    // Soft shadow, light around it, and soft edges: 0 to 1, 0 to 1, units.
    #[serde(skip_serializing_if = "usual")]
    pub shade: f32,
    #[serde(skip_serializing_if = "usual")]
    pub glow: f32,
    #[serde(skip_serializing_if = "none")]
    pub soft: Option<Num>,
    // How much of its line is drawn, and how much of an oval there is, clockwise from the top: 0 to 1.
    #[serde(skip_serializing_if = "none")]
    pub draw: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub part: Option<Num>,

    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<Spot>,
    // The way of a line as two formulas, across and down, in which `u` goes from 0 to 1. A band has another edge: a third
    // one is how far down that lies, and with a fourth one the last two are its way across and down.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub curve: Vec<String>,
    #[serde(skip_serializing_if = "usual")]
    pub d: String,
    // Another outline, and how far it has turned into that one.
    #[serde(skip_serializing_if = "usual")]
    pub into: String,
    #[serde(skip_serializing_if = "none")]
    pub morph: Option<Num>,
    #[serde(skip_serializing_if = "usual")]
    pub tips: [Tip; 2],
    #[serde(skip_serializing_if = "usual")]
    pub from: String,
    #[serde(skip_serializing_if = "usual")]
    pub to: String,
    #[serde(skip_serializing_if = "usual")]
    pub bend: Way,
    #[serde(skip_serializing_if = "usual")]
    pub paper: Paper,

    // {0>128} counts up, {v} is the number of its row, {name} its name, and {any formula:digits} works too.
    #[serde(skip_serializing_if = "usual")]
    pub text: String,
    #[serde(skip_serializing_if = "none")]
    pub size: Option<Num>,
    #[serde(skip_serializing_if = "usual")]
    pub font: String,
    #[serde(skip_serializing_if = "none")]
    pub weight: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub side: Option<Side>,
    #[serde(flatten)]
    pub letters: Letters,

    #[serde(skip_serializing_if = "usual")]
    pub icon: String,
    // Something from the shelf or of the recording, and the second of its movement; without that it plays from when it comes.
    #[serde(skip_serializing_if = "usual")]
    pub asset: String,
    #[serde(skip_serializing_if = "none")]
    pub play: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub chart: Option<Plot>,
    // The drawing of a part of the kind "graphic". Its time begins when the part comes.
    #[serde(skip_serializing_if = "none")]
    pub art: Option<Box<Art>>,
    #[serde(flatten)]
    pub shown: Shown,
    #[serde(flatten)]
    pub solid: Solid,

    // The table that its formulas and those of its parts read. Without it that is the one of `many`, or the first one.
    #[serde(skip_serializing_if = "usual")]
    pub data: String,
    #[serde(skip_serializing_if = "none")]
    pub many: Option<Many>,
    #[serde(skip_serializing_if = "none")]
    pub come: Option<Move>,
    #[serde(skip_serializing_if = "none")]
    pub go: Option<Move>,
    // Nothing of its parts is seen outside of its own box.
    #[serde(skip_serializing_if = "usual")]
    pub clip: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<Part>,
}

impl Part {
    // A line with two edges and what lies between them.
    pub fn band(&self) -> bool {
        self.kind == Kind::Line && self.curve.len() > 2
    }

    // Its numbers with their names and the bounds they are kept in.
    pub fn numbers(&mut self) -> Vec<(&'static str, &mut Num, f32, f32)> {
        const FAR: f32 = super::num::FAR;
        let all = [
            ("x", &mut self.x, -FAR, FAR),
            ("y", &mut self.y, -FAR, FAR),
            ("w", &mut self.w, 0.0, FAR),
            ("h", &mut self.h, 0.0, FAR),
            ("turn", &mut self.turn, -FAR, FAR),
            ("tip", &mut self.tip, -FAR, FAR),
            ("flip", &mut self.flip, -FAR, FAR),
            ("scale", &mut self.scale, 0.0, 100.0),
            ("alpha", &mut self.alpha, 0.0, 1.0),
            ("way", &mut self.way, -100.0, 100.0),
            ("thick", &mut self.thick, 0.0, 2000.0),
            ("round", &mut self.round, 0.0, 4000.0),
            ("soft", &mut self.soft, 0.0, 400.0),
            ("draw", &mut self.draw, 0.0, 1.0),
            ("part", &mut self.part, 0.0, 1.0),
            ("morph", &mut self.morph, 0.0, 1.0),
            ("size", &mut self.size, 0.0, 4000.0),
            ("weight", &mut self.weight, 1.0, 1000.0),
            ("play", &mut self.play, 0.0, 100_000.0),
        ];
        let picked = match &mut self.fill {
            Some(Fill::Many(s)) => s.at.as_mut(),
            _ => None,
        };
        let own = self.shown.numbers().into_iter().chain(self.solid.numbers());
        let there = all.into_iter().chain(own).chain(self.letters.numbers());
        let points = self.points.iter_mut().flat_map(|q| &mut q.0);
        there
            .filter_map(|(key, n, lo, hi)| n.as_mut().map(|n| (key, n, lo, hi)))
            .chain(points.map(|n| ("points", n, -FAR, FAR)))
            .chain(picked.map(|n| ("fill.at", n, 0.0, 1.0)))
            .collect()
    }
}
