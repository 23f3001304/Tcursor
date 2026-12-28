use super::art::Art;
use super::made::Made;
use super::object::Only;
use super::stand::Stand;
use super::words::Words;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const DEFAULT_STRENGTH: f32 = 0.6;
pub const MAX_STILLS: usize = 4;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum LookValue {
    Amount(f32),
    Word(String),
}

fn default_strength() -> f32 {
    DEFAULT_STRENGTH
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Look {
    pub id: String,
    pub look: String,
    pub start_ms: u32,
    pub end_ms: u32,
    #[serde(default)]
    pub whole: bool,
    #[serde(default = "default_strength")]
    pub strength: f32,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub set: BTreeMap<String, LookValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rect: Option<[f32; 4]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<[f32; 4]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stills: Vec<u32>,
    // The recipe of a free text. No other look has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<Box<Words>>,
    // An effect that was written, not picked. A free text can have one too: it works on its words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made: Option<Box<Made>>,
    // A drawing of its own. Only a graphic has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub art: Option<Box<Art>>,
    #[serde(default, skip_serializing_if = "Stand::is_usual")]
    pub stand: Stand,
    // The one object it is for, or that it leaves out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only: Option<Only>,
    #[serde(default)]
    pub layer: u32,
    // Whether its start and its end lie on a hard cut into or out of a scene. Only `remap_doc` knows.
    #[serde(skip)]
    pub flush: (bool, bool),
}

#[cfg(test)]
#[path = "look_tests.rs"]
mod tests;
