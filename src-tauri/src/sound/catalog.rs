use serde::Deserialize;
use std::sync::LazyLock;

// One sound that can be placed. Times are seconds. `hit` is the part of its length at which its strongest
// moment lies, and `fills` means that it goes on for as long as its block. `wave` is its picture on the card
// in the editor: how high it stands in each of 32 stretches, from 0 to 9.
#[derive(Deserialize, Clone, Debug)]
pub struct Entry {
    pub key: String,
    pub name: String,
    pub group: String,
    pub say: String,
    pub secs: f32,
    pub least: f32,
    pub most: f32,
    pub hit: f32,
    #[serde(default)]
    pub fills: bool,
    pub wave: String,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Named {
    pub key: String,
    pub name: String,
}

#[derive(Deserialize, Clone, Debug)]
pub struct StyleEntry {
    pub key: String,
    pub name: String,
    pub say: String,
    pub bpm: u32,
    pub wave: String,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Catalog {
    pub groups: Vec<Named>,
    pub effects: Vec<Entry>,
    pub styles: Vec<StyleEntry>,
}

// INVARIANT: the editor reads the same file, so a sound has one name and one length everywhere.
static ALL: LazyLock<Catalog> = LazyLock::new(|| {
    serde_json::from_str(include_str!("catalog.json")).expect("the list of sounds is broken")
});

pub fn catalog() -> &'static Catalog {
    &ALL
}

pub fn effect(key: &str) -> Option<&'static Entry> {
    ALL.effects.iter().find(|e| e.key == key)
}

pub fn style(key: &str) -> Option<&'static StyleEntry> {
    ALL.styles.iter().find(|s| s.key == key)
}

#[cfg(test)]
#[path = "catalog_tests.rs"]
mod tests;
