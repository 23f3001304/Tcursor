use serde::Deserialize;
use serde_json::Value;
use std::sync::OnceLock;

// A ready-made drawing: `art` is a whole one, and `when` tells the AI what it is good for.
#[derive(Deserialize, Debug)]
pub struct Graphic {
    pub key: String,
    pub name: String,
    pub group: String,
    pub say: String,
    #[serde(default)]
    pub when: String,
    pub secs: f32,
    // A figure or a party thing made of shapes. People may pick it, the AI leaves it alone unless the
    // user asks for a drawn look.
    #[serde(default)]
    pub playful: bool,
    pub art: Value,
}

pub fn graphics() -> &'static [Graphic] {
    static G: OnceLock<Vec<Graphic>> = OnceLock::new();
    G.get_or_init(|| {
        let read = |s: &str| {
            serde_json::from_str::<Vec<Graphic>>(s).expect("the bundled graphics are valid")
        };
        let mut all = read(include_str!("numbers.json"));
        all.extend(read(include_str!("charts.json")));
        all.extend(read(include_str!("diagrams.json")));
        all.extend(read(include_str!("figures.json")));
        all.extend(read(include_str!("interface.json")));
        all.extend(read(include_str!("film.json")));
        all.extend(read(include_str!("essay.json")));
        all.extend(read(include_str!("solids.json")));
        all
    })
}

pub fn ready(key: &str) -> Option<&'static Graphic> {
    graphics().iter().find(|g| g.key == key)
}
