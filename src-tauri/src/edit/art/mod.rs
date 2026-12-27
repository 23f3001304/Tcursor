pub mod commands;
pub mod num;
pub mod part;
pub mod patch;
pub mod ready;
pub mod row;
pub mod shape;
pub mod svg;
mod tone;

pub use patch::patched;
pub use tone::Tone;

use super::words::place::{Behind, Hold};
use part::moves::Move;
use part::Part;
use row::Row;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// The look that shows a drawing of its own: a chart, a diagram, a figure, whatever its parts make.
pub const GRAPHIC: &str = "graphic";

pub const MAX_SAY: usize = 200;
pub const MAX_ALL: usize = 1200;
pub const MAX_DEEP: usize = 8;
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

    // The pictures and models it uses.
    pub fn assets(&self) -> Vec<&str> {
        let mut out: Vec<&str> = self.all().iter().map(|p| p.asset.as_str()).collect();
        out.retain(|a| !a.is_empty());
        out.sort_unstable();
        out.dedup();
        out
    }
}

#[cfg(test)]
#[path = "art_tests.rs"]
mod tests;
