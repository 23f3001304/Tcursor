mod dress;
mod find;
mod mix;

pub use find::find;
pub use mix::mixed;

use crate::edit::art::ready::graphics::ready;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
    Form,
    Layout,
    Treatment,
    Movement,
}

pub const SORTS: [&str; 4] = ["form", "layout", "treatment", "movement"];

impl Sort {
    pub fn named(name: &str) -> Option<Sort> {
        let all = [Sort::Form, Sort::Layout, Sort::Treatment, Sort::Movement];
        SORTS.iter().position(|s| *s == name).map(|i| all[i])
    }

    pub fn name(self) -> &'static str {
        SORTS[self as usize]
    }
}

// What the main place of a layout takes: every form, one with its own headline because that of the layout lies on
// the place, only a photo, or a photo and what may be low.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Takes {
    #[default]
    Any,
    Own,
    Photo,
    Flat,
}

// One way to show something. `good` says which question it answers and what its rows are, `wrong` when to take
// another one, `words` what somebody may search for who does not know its name.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub key: String,
    pub name: String,
    pub kind: Sort,
    pub family: String,
    #[serde(rename = "for")]
    pub good: String,
    #[serde(default, rename = "not")]
    pub wrong: String,
    pub words: String,
    // A ready-made graphic that tells the same in more beats.
    #[serde(default)]
    pub like: String,
    // The part that can go on into the next picture.
    #[serde(default)]
    pub carry: String,
    // The beats of a form once a layout has taken its headline, so that it fills the room of it.
    #[serde(default)]
    pub room: BTreeMap<String, Value>,
    // Its headline is the picture itself, or belongs to it, and stays in it.
    #[serde(default)]
    pub keeps: bool,
    // It can stand in a strip three times as wide as high.
    #[serde(default)]
    pub flat: bool,
    #[serde(default)]
    pub takes: Takes,
    // The main place of the layout lies on a strong colour, so that a form in it needs its own ground.
    #[serde(default)]
    pub panel: bool,
    // What goes into the places of a layout, by the ids of its parts, and what changes on a tall picture.
    #[serde(default)]
    pub holes: BTreeMap<String, String>,
    #[serde(default)]
    pub tall: String,
    #[serde(default)]
    pub secs: f32,
    #[serde(default)]
    art: Value,
    // What a treatment does to pictures, and the parts it adds: over each picture, under all and over all.
    #[serde(default)]
    pub photo: Value,
    #[serde(default)]
    pub veil: Value,
    #[serde(default)]
    pub under: Value,
    #[serde(default)]
    pub top: Value,
    // How a movement lets the parts come one after the other: a `come` with the `step` between two of them.
    #[serde(default)]
    pub each: Value,
}

impl Entry {
    // A complete drawing, and not a change that is laid over one.
    pub fn is_whole(&self) -> bool {
        self.art()["parts"].is_array()
    }

    // Without a drawing of its own it is the ready-made one with the same key.
    pub fn art(&self) -> &Value {
        match &self.art {
            Value::Null => ready(&self.key).map_or(&Value::Null, |g| &g.art),
            own => own,
        }
    }
}

const FILES: [&str; 11] = [
    include_str!("forms/amounts.json"),
    include_str!("forms/order.json"),
    include_str!("forms/time.json"),
    include_str!("forms/parts.json"),
    include_str!("forms/ways.json"),
    include_str!("forms/places.json"),
    include_str!("forms/words.json"),
    include_str!("forms/large.json"),
    include_str!("layouts.json"),
    include_str!("treatments.json"),
    include_str!("movements.json"),
];

pub fn library() -> &'static [Entry] {
    static ALL: OnceLock<Vec<Entry>> = OnceLock::new();
    ALL.get_or_init(|| {
        let read = |s: &&str| serde_json::from_str::<Vec<Entry>>(s).expect("the library is valid");
        FILES.iter().flat_map(read).collect()
    })
}

pub fn entry(key: &str) -> Option<&'static Entry> {
    library().iter().find(|e| e.key == key)
}

#[cfg(test)]
#[path = "library_tests.rs"]
mod tests;
