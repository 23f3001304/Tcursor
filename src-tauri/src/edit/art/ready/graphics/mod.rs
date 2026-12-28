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
    pub art: Value,
}

pub fn graphics() -> &'static [Graphic] {
    static G: OnceLock<Vec<Graphic>> = OnceLock::new();
    G.get_or_init(|| {
        let read = |s: &str| {
            serde_json::from_str::<Vec<Graphic>>(s).expect("the bundled graphics are valid")
        };
        let mut all = read(include_str!("editorial.json"));
        all.extend(read(include_str!("numbers.json")));
        all.extend(read(include_str!("charts.json")));
        all.extend(read(include_str!("diagrams.json")));
        all.extend(read(include_str!("figures.json")));
        all.extend(read(include_str!("interface.json")));
        all.extend(read(include_str!("film.json")));
        all.extend(read(include_str!("essay.json")));
        all.extend(read(include_str!("solids.json")));
        all.extend(read(include_str!("forms.json")));
        all
    })
}

// The ones to choose from. A few old ones only live on in the films that have them.
pub fn offered() -> impl Iterator<Item = &'static Graphic> {
    static R: OnceLock<Vec<String>> = OnceLock::new();
    let retired = R.get_or_init(|| {
        serde_json::from_str(include_str!("retired.json")).expect("a list of keys")
    });
    graphics().iter().filter(|g| !retired.contains(&g.key))
}

pub fn ready(key: &str) -> Option<&'static Graphic> {
    graphics().iter().find(|g| g.key == key)
}
