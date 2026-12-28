use super::{patched, Made};
use crate::edit::words::recipes::{recipes, Group};
use crate::edit::words::{self, Words};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::OnceLock;

#[derive(Deserialize)]
struct Written {
    key: String,
    name: String,
    group: String,
    say: String,
    secs: f32,
    #[serde(default)]
    best: Option<f32>,
    #[serde(default)]
    words: Option<Value>,
    made: Value,
}

// An effect that is there from the beginning. Whoever picks it gets a copy with every formula and every
// slider, to change as they like.
#[derive(Serialize, Debug)]
pub struct Ready {
    pub key: String,
    pub name: String,
    pub group: String,
    pub say: String,
    pub secs: f32,
    // How far into it a picture shows it best, from 0 to 1.
    pub best: f32,
    // One that works on words brings some to begin with.
    pub words: Option<Words>,
    pub made: Made,
}

#[derive(Serialize, Debug)]
pub struct AllReady {
    pub groups: Vec<Group>,
    pub all: Vec<Ready>,
}

const BEST: f32 = 0.45;
const FILES: [&str; 23] = [
    include_str!("cuts.json"),
    include_str!("cuts/grids.json"),
    include_str!("cuts/blocks.json"),
    include_str!("cuts/letters.json"),
    include_str!("stage.json"),
    include_str!("print.json"),
    include_str!("glass.json"),
    include_str!("space.json"),
    include_str!("type.json"),
    include_str!("styles/dither.json"),
    include_str!("styles/signs.json"),
    include_str!("styles/print.json"),
    include_str!("styles/signal.json"),
    include_str!("styles/drawn.json"),
    include_str!("styles/surface.json"),
    include_str!("styles/colour.json"),
    include_str!("styles/time.json"),
    include_str!("styles/shine.json"),
    include_str!("styles/through.json"),
    include_str!("styles/flash.json"),
    include_str!("words/material.json"),
    include_str!("words/light.json"),
    include_str!("words/space.json"),
];

fn read(text: &str) -> Vec<Result<Ready, String>> {
    let all: Vec<Written> = match serde_json::from_str(text) {
        Ok(all) => all,
        Err(e) => return vec![Err(e.to_string())],
    };
    let one = |w: Written| {
        let mut made = patched(&Made::default(), &w.made).map_err(|e| format!("{}: {e}", w.key))?;
        let words = w.words.map(|v| words::patched(&Words::default(), &v));
        let words = words.transpose().map_err(|e| format!("{}: {e}", w.key))?;
        made.like = w.key.clone();
        made.name = w.name.clone();
        made.say = w.say.clone();
        Ok(Ready {
            key: w.key,
            name: w.name,
            group: w.group,
            say: w.say,
            secs: w.secs,
            best: w.best.unwrap_or(BEST),
            words,
            made,
        })
    };
    all.into_iter().map(one).collect()
}

pub fn ready() -> &'static AllReady {
    static R: OnceLock<AllReady> = OnceLock::new();
    R.get_or_init(|| {
        let all: Vec<Ready> = FILES.iter().flat_map(|f| read(f)).flatten().collect();
        let mut groups: Vec<Group> =
            serde_json::from_str(include_str!("groups.json")).unwrap_or_default();
        // Those that work on words stand under the same headings as the ready texts.
        let shared = recipes().groups.iter();
        groups.extend(
            shared
                .filter(|g| all.iter().any(|r| r.group == g.key))
                .cloned(),
        );
        AllReady { groups, all }
    })
}

pub fn named(key: &str) -> Option<&'static Ready> {
    ready().all.iter().find(|r| r.key == key)
}

#[cfg(test)]
#[path = "recipes_tests.rs"]
mod tests;
