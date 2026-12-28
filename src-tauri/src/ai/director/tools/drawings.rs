use super::{Reply, Tool};
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::ops::kinds::{must, Kind};
use crate::ai::director::ops::read::Args;
use crate::edit::art::ready::{
    graphics::{graphics, Graphic},
    icons, styles,
};

const MOST_ICONS: usize = 40;

pub const FIND_ICONS: Tool = Tool {
    name: "find_icons",
    title: "Looking for a sign",
    say: "The names of the signs a graphic can use, by a word, such as clock, user, chart or lock. English words, one thing at a time.",
    timed: false,
    fields: &[must("word", Kind::Words(40), "")],
    run: find,
};

fn find(_: &mut Workspace, a: &Args) -> Result<Reply, String> {
    let word = a.text("word").unwrap_or_default();
    let found = icons::find(&word, MOST_ICONS);
    if found.is_empty() {
        return Err(format!(
            "There is no sign for \"{word}\". Try a simpler or a wider word"
        ));
    }
    Ok(Reply::text(found.join(", ")))
}

pub fn keys() -> String {
    let all: Vec<&str> = graphics().iter().map(|g| g.key.as_str()).collect();
    all.join(", ")
}

// A ready-made drawing with the names of what is usually changed about it.
fn said(g: &Graphic) -> String {
    let mut own: Vec<String> = Vec::new();
    for (name, rows) in g.art["data"].as_object().into_iter().flatten() {
        own.push(format!("data {name} {rows}"));
    }
    let parts = g.art["parts"].as_array().into_iter().flatten();
    let words = parts.filter_map(|p| Some((p["id"].as_str()?, p["text"].as_str()?)));
    own.extend(words.map(|(id, text)| format!("{id} \"{text}\"")));
    let own = own.join("; ");
    format!(
        "{}: {} For when {}. About {} s. {own}",
        g.key, g.say, g.when, g.secs
    )
}

pub fn list() -> String {
    let (playful, all): (Vec<&Graphic>, Vec<&Graphic>) = graphics().iter().partition(|g| g.playful);
    let all: Vec<String> = all.into_iter().map(said).collect();
    let playful: Vec<&str> = playful.iter().map(|g| g.key.as_str()).collect();
    let styles = styles::styles()
        .iter()
        .map(|s| format!("{}: {}", s.key, s.say));
    format!(
        "Give one as \"like\".\n{}\n\nOnly when the user asks for something drawn or childlike: {}.\n\nSets of colours, for \"style\":\n{}",
        all.join("\n"),
        playful.join(", "),
        styles.collect::<Vec<_>>().join("\n")
    )
}
