pub mod commands;
pub mod num;
pub mod part;
pub mod patch;
pub mod ready;
pub mod row;
pub mod shape;
pub mod svg;
mod tone;
pub mod view;

pub use patch::patched;
pub use tone::Tone;

use super::words::place::{Behind, Hold};
use part::film::{film, Film, MAX_MOMENTS, SIGN};
use part::moves::Move;
use part::Part;
use row::Row;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use view::Stop;

// The look that shows a drawing of its own: a chart, a diagram, a figure, whatever its parts make.
pub const GRAPHIC: &str = "graphic";

pub const MAX_SAY: usize = 200;
pub const MAX_ALL: usize = 1200;
pub const MAX_DEEP: usize = 8;
// How far drawings from the shelf that hold others are followed.
const DEEP: u8 = 3;
pub const MAX_LISTS: usize = 12;
pub const SIDES: (f32, f32) = (40.0, 8000.0);

pub(crate) fn usual<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

// How the sheet lies on the picture: with room around it, or over all of it.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Fit {
    #[default]
    Inside,
    Cover,
}

// A drawing. Its parts lie on a sheet of `size` units with 0, 0 at the top left, as in an SVG, and the first
// part lies at the bottom. `tones` gives names to colours and `data` to tables, so that changing one place
// changes all parts that use it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Art {
    // What it shows, in a few words. It is its name on the timeline.
    pub say: String,
    // The ready-made one it was made from, and the set of colours it wears.
    #[serde(skip_serializing_if = "usual")]
    pub like: String,
    #[serde(skip_serializing_if = "usual")]
    pub style: String,
    pub size: [f32; 2],
    #[serde(skip_serializing_if = "usual")]
    pub fit: Fit,
    #[serde(skip_serializing_if = "usual")]
    pub hold: Hold,
    #[serde(skip_serializing_if = "usual")]
    pub font: String,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub tones: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub data: BTreeMap<String, Vec<Row>>,
    pub parts: Vec<Part>,
    #[serde(skip_serializing_if = "usual")]
    pub behind: Behind,
    // The camera that flies over the sheet. With it the sheet fills the picture, and things move with a soft streak.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub view: Vec<Stop>,
    // How much of a frame the shutter is open. Without it that is half of one when there is a camera, else nothing.
    #[serde(skip_serializing_if = "usual")]
    pub blur: Option<f32>,
    // How all of it comes and goes. Without `go` it fades at its end.
    #[serde(skip_serializing_if = "usual")]
    pub come: Option<Move>,
    #[serde(skip_serializing_if = "usual")]
    pub go: Option<Move>,
}

impl Default for Art {
    fn default() -> Self {
        Art {
            say: String::new(),
            like: String::new(),
            style: String::new(),
            size: [1600.0, 900.0],
            fit: Fit::Inside,
            hold: Hold::Picture,
            font: String::new(),
            tones: BTreeMap::new(),
            data: BTreeMap::new(),
            parts: Vec::new(),
            behind: Behind::default(),
            view: Vec::new(),
            blur: None,
            come: None,
            go: None,
        }
    }
}

impl Art {
    // Every part, those inside of others too.
    pub fn all(&self) -> Vec<&Part> {
        fn into<'a>(parts: &'a [Part], out: &mut Vec<&'a Part>) {
            for p in parts {
                out.push(p);
                into(&p.parts, out);
            }
        }
        let mut out = Vec::new();
        into(&self.parts, &mut out);
        out
    }

    // A table by its name, or the first one.
    pub fn table(&self, name: &str) -> &[Row] {
        let own = self.data.get(name);
        let first = || self.data.values().next().filter(|_| name.is_empty());
        own.or_else(first).map_or(&[], |rows| rows)
    }

    // Every part that shows a picture, also in the drawings from the shelf that lie in it.
    fn pictures(&self, deep: u8, each: &mut impl FnMut(Film, &Part)) {
        for p in self.all().iter().filter(|p| !p.asset.is_empty()) {
            if let Some(f) = film(&p.asset) {
                each(f, p);
            } else if let Some(own) = crate::shelf::drawing(&p.asset).filter(|_| deep > 0) {
                own.pictures(deep - 1, each);
            }
        }
    }

    // Shows all of a picture again where it showed only this object.
    pub fn forget(&mut self, object: &str) {
        fn of(parts: &mut [Part], object: &str) {
            for p in parts {
                if p.shown.only == object {
                    p.shown.only.clear();
                }
                of(&mut p.parts, object);
            }
        }
        of(&mut self.parts, object);
    }

    // What it shows of the recording.
    pub fn films(&self) -> Vec<Film> {
        let mut out = Vec::new();
        self.pictures(DEEP, &mut |f, _| {
            if !out.contains(&f) {
                out.push(f);
            }
        });
        out
    }

    // The objects it cuts out of the recording, and out of which picture.
    pub fn cut_outs(&self) -> Vec<(Film, String)> {
        let mut out = Vec::new();
        self.pictures(DEEP, &mut |f, p| {
            let own = (f, p.shown.only.clone());
            if !own.1.is_empty() && !out.contains(&own) {
                out.push(own);
            }
        });
        out
    }

    // The moments of the recording among them.
    pub fn moments(&self) -> Vec<u32> {
        let all = self.films().into_iter().filter_map(|f| match f {
            Film::Moment(ms) => Some(ms),
            _ => None,
        });
        all.take(MAX_MOMENTS).collect()
    }

    // The pictures and models it uses.
    pub fn assets(&self) -> Vec<&str> {
        let mut out: Vec<&str> = self.all().iter().map(|p| p.asset.as_str()).collect();
        out.retain(|a| !a.is_empty() && !a.starts_with(SIGN));
        out.sort_unstable();
        out.dedup();
        out
    }
}

#[cfg(test)]
#[path = "art_tests.rs"]
mod tests;
