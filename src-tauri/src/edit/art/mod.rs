pub mod braces;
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
pub mod when;

pub use patch::patched;
pub use tone::Tone;

use super::words::place::{Behind, Hold};
use num::{Num, ALONG, NAMES};
use part::film::{film, Film, MAX_MOMENTS, SIGN};
use part::moves::Move;
use part::Part;
use row::Row;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::BTreeMap;
use view::Stop;

// The look that shows a drawing of its own: a chart, a diagram, a figure, whatever its parts make.
pub const GRAPHIC: &str = "graphic";

pub const MAX_SAY: usize = 200;
pub const MAX_ALL: usize = 1200;
pub const MAX_DEEP: usize = 8;
pub const MAX_LISTS: usize = 12;
// An icon, a colour or a picture that each row of the table brings.
pub const OF_ROW: &str = "row";
pub const SIDES: (f32, f32) = (40.0, 8000.0);

pub(crate) fn usual<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

// How the sheet lies on the picture: with room around it, or over all of it. `page` is over all of it too, and the sheet
// takes the shape of the picture: its shorter side is `SHORT` units and formulas know the rest as `wide` and `high`.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Fit {
    #[default]
    Inside,
    Cover,
    Page,
}

pub const SHORT: f32 = 900.0;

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
    // Numbers with a name that every formula of the drawing knows. They are led by keys and tell its story: a part that
    // follows one moves together with all others that do.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub beats: BTreeMap<String, Num>,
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
            beats: BTreeMap::new(),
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

    // The same as it lies on a picture of this shape.
    pub fn on(&self, page: [f32; 2]) -> Cow<'_, Art> {
        let k = SHORT / page[0].min(page[1]).max(1.0);
        let size = page.map(|v| (v * k).round());
        if self.fit != Fit::Page || self.size == size {
            return Cow::Borrowed(self);
        }
        Cow::Owned(Art {
            size,
            ..self.clone()
        })
    }

    // What its formulas know, by name. `along` is for those that are worked out along a line or a text.
    pub fn names(&self, along: bool) -> Vec<&str> {
        let all: &[&str] = if along { ALONG } else { NAMES };
        let own = self.beats.keys().map(String::as_str);
        all.iter().copied().chain(own).collect()
    }

    // A table by its name, or the first one.
    pub fn table(&self, name: &str) -> &[Row] {
        let own = self.data.get(name);
        let first = || self.data.values().next().filter(|_| name.is_empty());
        own.or_else(first).map_or(&[], |rows| rows)
    }

    // It and every drawing that lies in it, however deep.
    pub fn whole(&self) -> Vec<&Art> {
        let mut out = vec![self];
        let own = self.all().into_iter().filter_map(|p| p.art.as_deref());
        out.extend(own.flat_map(Art::whole));
        out
    }

    // Every picture that a part or a row of a table names.
    fn pictures(&self) -> Vec<&str> {
        let whole = self.whole();
        let parts = whole.iter().flat_map(|a| a.all());
        let parts = parts.map(|p| p.asset.as_str());
        let rows = whole.iter().flat_map(|a| a.data.values().flatten());
        let rows = rows.map(|r| r.asset.as_str());
        let named = parts.filter(|a| *a != OF_ROW).chain(rows);
        named.filter(|a| !a.is_empty()).collect()
    }

    // What it shows of the recording, also in the drawings from the shelf that lie in it.
    pub fn films(&self) -> Vec<Film> {
        fn into(art: &Art, deep: u8, out: &mut Vec<Film>) {
            for asset in art.pictures() {
                if let Some(f) = film(asset) {
                    if !out.contains(&f) {
                        out.push(f);
                    }
                } else if let Some(own) = crate::shelf::drawing(asset).filter(|_| deep > 0) {
                    into(&own, deep - 1, out);
                }
            }
        }
        let mut out = Vec::new();
        into(self, 3, &mut out);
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
        let mut out = self.pictures();
        out.retain(|a| !a.starts_with(SIGN));
        out.sort_unstable();
        out.dedup();
        out
    }
}

#[cfg(test)]
#[path = "art_tests.rs"]
mod tests;
