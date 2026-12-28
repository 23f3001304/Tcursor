use super::super::num::Num;
use super::super::usual;
use super::super::when::When;
use super::stage::Bound;
use serde::{Deserialize, Serialize};

fn none<T>(v: &Option<T>) -> bool {
    v.is_none()
}

// What a picture shows when it is nothing from the shelf: the window as it is recorded, the webcam, or one moment
// of the recording by its second. They are written as @screen, @cam and @12.5.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Film {
    Screen,
    Cam,
    Moment(u32),
}

// No other asset begins with this sign.
pub const SIGN: char = '@';

pub fn film(asset: &str) -> Option<Film> {
    match asset.strip_prefix(SIGN)? {
        "screen" => Some(Film::Screen),
        "cam" => Some(Film::Cam),
        secs => {
            let secs: f32 = secs.trim_end_matches('s').parse().ok()?;
            let fine = secs.is_finite() && (0.0..=86_400.0).contains(&secs);
            fine.then_some(Film::Moment((secs * 1000.0).round() as u32))
        }
    }
}

// The part of a picture that fills its box, in shares of the picture, and how much closer than that it is seen.
// Without a box it is all of the picture. Every one of them can move: that is a push into the picture.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct See {
    #[serde(skip_serializing_if = "none")]
    pub x: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub y: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub w: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub h: Option<Num>,
    #[serde(skip_serializing_if = "none")]
    pub zoom: Option<Num>,
}

// A picture in one colour, from black to it, or in two: what is dark takes the first one and what is light the
// second. `much` is how much of its own colours it loses.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Tint {
    pub tones: Vec<String>,
    pub much: f32,
}

impl Default for Tint {
    fn default() -> Self {
        Tint {
            tones: Vec::new(),
            much: 1.0,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Marks {
    // A felt pen runs over them, one after the other.
    #[default]
    Marker,
    Under,
    // A frame around each of them, with its name.
    Frame,
    // They stay as they are, and the rest gets dark.
    Focus,
}

// Places of a picture that are pointed out. `on` are their boxes in shares of the picture, in reading order. They
// begin `at` seconds after the start and are all there after `secs` more.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Mark {
    pub kind: Marks,
    pub on: Vec<[f32; 4]>,
    #[serde(skip_serializing_if = "usual")]
    pub tone: String,
    pub at: When,
    pub secs: f32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub names: Vec<String>,
}

impl Default for Mark {
    fn default() -> Self {
        Mark {
            kind: Marks::Marker,
            on: Vec::new(),
            tone: String::new(),
            at: When::from(0.4),
            secs: 0.9,
            names: Vec::new(),
        }
    }
}

pub const MAX_MARKS: usize = 8;
pub const MAX_PLACES: usize = 24;
pub const MAX_MOMENTS: usize = 8;

// What only counts for a picture. All of it lies in the part itself when it is written.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Shown {
    #[serde(skip_serializing_if = "none")]
    pub see: Option<See>,
    #[serde(skip_serializing_if = "none")]
    pub tint: Option<Tint>,
    // The object of the recording that is left of it. Nothing is around it then.
    #[serde(skip_serializing_if = "usual")]
    pub only: String,
    // How much it looks like an old television, 0 to 1.
    #[serde(skip_serializing_if = "none")]
    pub tube: Option<Num>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<Mark>,
}

impl Shown {
    pub fn numbers(&mut self) -> Vec<Bound<'_>> {
        let mut all: Vec<Bound> = vec![("tube", &mut self.tube, 0.0, 1.0)];
        if let Some(s) = &mut self.see {
            all.extend([
                ("see.x", &mut s.x, -1.0, 2.0),
                ("see.y", &mut s.y, -1.0, 2.0),
                ("see.w", &mut s.w, 0.01, 4.0),
                ("see.h", &mut s.h, 0.01, 4.0),
                ("see.zoom", &mut s.zoom, 0.1, 40.0),
            ]);
        }
        all
    }

    pub fn tidy(&mut self) {
        let within = |v: f32, hi: f32| if v.is_finite() { v.clamp(0.0, hi) } else { 0.0 };
        if let Some(t) = &mut self.tint {
            t.much = within(t.much, 1.0);
        }
        self.marks.truncate(MAX_MARKS);
        for m in &mut self.marks {
            m.at.tidy(0.0, 600.0);
            m.secs = within(m.secs, 60.0);
            m.on.truncate(MAX_PLACES);
            m.names.truncate(MAX_PLACES);
            m.on.retain(|b| b.iter().all(|v| v.is_finite()) && b[2] > 0.0 && b[3] > 0.0);
        }
    }
}

#[cfg(test)]
#[path = "film_tests.rs"]
mod tests;
