use crate::edit::look::LookValue;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    Depth,
    Point,
    Click,
    Blur,
    Cut,
    Light,
    Words,
}

pub const PLACES: [Place; 7] = [
    Place::Depth,
    Place::Point,
    Place::Click,
    Place::Blur,
    Place::Cut,
    Place::Light,
    Place::Words,
];

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Pick,
    Amount,
    Colour,
    Words,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Need {
    Rect,
    Parts,
    Stills,
}

#[derive(Deserialize, Debug)]
pub struct Named {
    pub key: String,
    pub name: String,
}

#[derive(Deserialize, Debug)]
pub struct When {
    pub key: String,
    pub is: String,
}

#[derive(Deserialize, Debug)]
pub struct Setting {
    pub key: String,
    pub name: String,
    pub kind: Kind,
    #[serde(default)]
    pub choices: Vec<Named>,
    #[serde(default)]
    pub to: Vec<f32>,
    pub first: LookValue,
    pub when: Option<When>,
}

pub const MAX_WORDS: usize = 400;

impl Setting {
    pub fn takes(&self, v: &LookValue) -> bool {
        match (self.kind, v) {
            (Kind::Amount, LookValue::Amount(a)) => (0.0..=1.0).contains(a),
            (Kind::Pick, LookValue::Word(w)) => self.choices.iter().any(|c| c.key == *w),
            (Kind::Colour, LookValue::Word(w)) => super::core::opts::rgb(w).is_some(),
            (Kind::Words, LookValue::Word(w)) => w.chars().count() <= MAX_WORDS,
            _ => false,
        }
    }
}

#[derive(Deserialize, Debug)]
pub struct Entry {
    pub key: String,
    pub name: String,
    pub group: String,
    pub place: Place,
    pub say: String,
    pub secs: f32,
    pub whole: bool,
    pub steady: bool,
    pub needs: Vec<Need>,
    pub set: Vec<Setting>,
    // How far into the block it looks its best, from 0 to 1. Most follow the rule of their place.
    pub best: Option<f32>,
    // What the picture behind the words does by itself. The sliders for it begin there.
    pub behind: Option<Behind>,
}

#[derive(Deserialize, Clone, Copy, Debug, Default)]
#[serde(default)]
pub struct Behind {
    pub dark: f32,
    pub soft: f32,
}

impl Entry {
    pub fn best_secs(&self) -> f32 {
        let usual = match self.place {
            Place::Click => 0.1,
            Place::Cut => 0.42,
            Place::Depth => 0.45,
            _ => 0.5,
        };
        self.best.unwrap_or(usual) * self.secs
    }
}

#[derive(Deserialize, Debug)]
pub struct MixPart {
    pub look: String,
    pub strength: Option<f32>,
    #[serde(default)]
    pub set: BTreeMap<String, LookValue>,
}

#[derive(Deserialize, Debug)]
pub struct Mix {
    pub key: String,
    pub name: String,
    pub say: String,
    pub parts: Vec<MixPart>,
}

#[derive(Deserialize, Debug)]
pub struct Catalog {
    pub groups: Vec<Named>,
    pub looks: Vec<Entry>,
    pub mixes: Vec<Mix>,
}

pub fn catalog() -> &'static Catalog {
    static C: OnceLock<Catalog> = OnceLock::new();
    C.get_or_init(|| {
        serde_json::from_str(include_str!("catalog.json")).expect("the bundled catalogue is valid")
    })
}

pub fn entry(key: &str) -> Option<&'static Entry> {
    static BY_KEY: OnceLock<HashMap<&'static str, &'static Entry>> = OnceLock::new();
    BY_KEY
        .get_or_init(|| {
            catalog()
                .looks
                .iter()
                .map(|e| (e.key.as_str(), e))
                .collect()
        })
        .get(key)
        .copied()
}

pub fn mix(key: &str) -> Option<&'static Mix> {
    catalog().mixes.iter().find(|m| m.key == key)
}

#[cfg(test)]
#[path = "catalog_tests.rs"]
mod tests;
