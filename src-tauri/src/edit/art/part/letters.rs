use super::super::num::Num;
use super::super::usual;
use super::super::when::When;
use super::kinds::Fill;
use super::stage::Bound;
use crate::export::looks::ink::letters::fonts::cut::{SLANT, WIDTH};
use serde::{Deserialize, Serialize};

fn none<T>(v: &Option<T>) -> bool {
    v.is_none()
}

// What is different about words in *stars*, and a felt pen that runs over them: `mark` is its colour, and it sets
// off `at` seconds after the start. What is missing stays as in the rest.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Star {
    #[serde(skip_serializing_if = "usual")]
    pub font: String,
    #[serde(skip_serializing_if = "none")]
    pub weight: Option<u16>,
    #[serde(skip_serializing_if = "none")]
    pub stretch: Option<f32>,
    pub size: f32,
    #[serde(skip_serializing_if = "none")]
    pub fill: Option<Fill>,
    #[serde(skip_serializing_if = "usual")]
    pub mark: String,
    pub at: When,
    pub secs: f32,
}

impl Default for Star {
    fn default() -> Self {
        Star {
            font: String::new(),
            weight: None,
            stretch: None,
            size: 1.0,
            fill: None,
            mark: String::new(),
            at: When::from(0.4),
            secs: 0.6,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Top,
    #[default]
    Middle,
    Bottom,
}

impl Level {
    // The share of the height that is left over above the lines.
    pub fn above(self) -> f32 {
        match self {
            Level::Top => 0.0,
            Level::Middle => 0.5,
            Level::Bottom => 1.0,
        }
    }
}

// What only counts for words. All of it lies in the part itself when it is written.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Letters {
    // How wide the rounded letters are cut, in percent, and how far they lean, in degrees. As in the weight, `u` is
    // the place of a letter in its text.
    #[serde(skip_serializing_if = "none")]
    pub stretch: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub slant: Option<Num>,
    // The room added after a letter, and from one line to the next, in ems.
    #[serde(skip_serializing_if = "none")]
    pub space: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub leap: Option<f32>,
    // Where its lines stand in the height it has, or around `y` without one.
    #[serde(skip_serializing_if = "usual")]
    pub level: Level,
    // All figures as wide as each other, for columns of numbers and for one that counts.
    #[serde(skip_serializing_if = "usual")]
    pub even: bool,
    #[serde(skip_serializing_if = "none")]
    pub star: Option<Star>,
    // How large the circle is that the words run around, from its middle at x, y. Below 0 they stand on its lower
    // half and are read from the left to the right.
    #[serde(skip_serializing_if = "none")]
    pub ring: Option<Num>,
    // The line where the next letter would be typed, and how much of it is seen.
    #[serde(skip_serializing_if = "none")]
    pub caret: Option<Num>,
}

impl Letters {
    pub fn numbers(&mut self) -> Vec<Bound<'_>> {
        vec![
            ("stretch", &mut self.stretch, WIDTH[0], WIDTH[1]),
            ("slant", &mut self.slant, 0.0, SLANT),
            ("space", &mut self.space, -0.15, 2.0),
            ("ring", &mut self.ring, -20000.0, 20000.0),
            ("caret", &mut self.caret, 0.0, 1.0),
        ]
    }

    pub fn tidy(&mut self) {
        let keep = |v: &mut Option<f32>, lo: f32, hi: f32| {
            *v = v.filter(|v| v.is_finite()).map(|v| v.clamp(lo, hi));
        };
        keep(&mut self.leap, 0.5, 3.0);
        if let Some(s) = &mut self.star {
            let within = |v: f32, lo: f32, hi: f32, or: f32| match v.is_finite() {
                true => v.clamp(lo, hi),
                false => or,
            };
            keep(&mut s.stretch, WIDTH[0], WIDTH[1]);
            s.size = within(s.size, 0.3, 3.0, 1.0);
            s.at.tidy(0.0, 600.0);
            s.secs = within(s.secs, 0.0, 60.0, 0.0);
        }
    }
}
