use super::{Reply, Tool};
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::ops::kinds::{must, Kind};
use crate::ai::director::ops::read::Args;
use crate::edit::art::ready::{
    graphics::{offered, Graphic},
    icons, styles,
};
use serde_json::Value;

const MOST_ICONS: usize = 40;
// A table with more rows is shortened to so many.
const ROWS: usize = 12;
const SOME: usize = 3;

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
    let all: Vec<&str> = offered().map(|g| g.key.as_str()).collect();
    all.join(", ")
}

// Enough rows to see what a row is. The rest of a long table is only counted.
fn table(name: &str, rows: &Value) -> String {
    let all = rows.as_array().map_or(&[][..], |r| r);
    if all.len() <= ROWS {
        return format!("data {name} {rows}");
    }
    let some: Vec<String> = all[..SOME].iter().map(few).collect();
    let more = all.len() - SOME;
    format!(
        "data {name} [{}, and {more} more like these]",
        some.join(", ")
    )
}

// A row, shortened when it has many numbers.
fn few(row: &Value) -> String {
    match row.as_array() {
        Some(all) if all.len() > ROWS => {
            let some: Vec<String> = all[..SOME].iter().map(Value::to_string).collect();
            format!("[{}, ... {} in all]", some.join(", "), all.len())
        }
        _ => row.to_string(),
    }
}

// A ready-made drawing with the names of what is usually changed about it.
fn said(g: &Graphic) -> String {
    let mut own: Vec<String> = Vec::new();
    for (name, rows) in g.art["data"].as_object().into_iter().flatten() {
        own.push(table(name, rows));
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
    let (forms, own): (Vec<_>, Vec<_>) = offered().partition(|g| g.group == "forms");
    let all: Vec<String> = own.into_iter().map(said).collect();
    let forms: Vec<&str> = forms.iter().map(|g| g.key.as_str()).collect();
    let styles = styles::styles()
        .iter()
        .map(|s| format!("{}: {}", s.key, s.say));
    format!(
        "Give one as \"like\".\n{}\nWhole pages, which find_design tells more about: {}.\n\nSets of colours, for \"style\":\n{}",
        all.join("\n"),
        forms.join(", "),
        styles.collect::<Vec<_>>().join("\n")
    )
}
