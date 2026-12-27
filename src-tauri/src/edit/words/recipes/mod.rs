use serde::Deserialize;
use serde_json::Value;
use std::sync::OnceLock;

// A ready-made part of a free text. `words` is a change to be laid over it.
#[derive(Deserialize, Debug)]
pub struct Recipe {
    pub key: String,
    pub name: String,
    #[serde(default)]
    pub group: String,
    pub say: String,
    #[serde(default)]
    pub secs: f32,
    pub words: Value,
}

#[derive(Deserialize, Debug)]
pub struct Group {
    pub key: String,
    pub name: String,
}

// `textures` are a part of `ink`: what letters are made of. `styles` say how letters look, `motions` how they move, and `texts` are whole texts made of one of each.
#[derive(Deserialize, Debug)]
pub struct Recipes {
    pub groups: Vec<Group>,
    pub styles: Vec<Recipe>,
    pub textures: Vec<Recipe>,
    pub motions: Vec<Recipe>,
    pub texts: Vec<Recipe>,
}

pub fn recipes() -> &'static Recipes {
    static R: OnceLock<Recipes> = OnceLock::new();
    R.get_or_init(|| {
        let read =
            |s: &str| serde_json::from_str::<Value>(s).expect("the bundled recipes are valid");
        let mut all = read(include_str!("motions.json"));
        all["styles"] = read(include_str!("styles.json"));
        all["textures"] = read(include_str!("textures.json"));
        all["texts"] = read(include_str!("texts.json"));
        serde_json::from_value(all).expect("the bundled recipes are whole")
    })
}

pub fn named<'a>(all: &'a [Recipe], key: &str) -> Option<&'a Recipe> {
    all.iter().find(|r| r.key == key)
}

#[cfg(test)]
#[path = "recipes_tests.rs"]
mod tests;
