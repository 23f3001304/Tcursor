use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub const FIRST: &str = "night";

// A set of colours by what they are for, with the letters that go with them.
#[derive(Deserialize, Debug)]
pub struct Style {
    pub key: String,
    pub name: String,
    pub say: String,
    pub font: String,
    pub tones: BTreeMap<String, String>,
}

pub fn styles() -> &'static [Style] {
    static S: OnceLock<Vec<Style>> = OnceLock::new();
    S.get_or_init(|| {
        serde_json::from_str(include_str!("styles.json")).expect("the bundled styles are valid")
    })
}

pub fn style(key: &str) -> Option<&'static Style> {
    styles().iter().find(|s| s.key == key)
}
