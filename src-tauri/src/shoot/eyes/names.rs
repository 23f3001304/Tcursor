use crate::shoot::page::thing::{Sort, Thing};
use crate::shoot::steps::never::plain;

// What a step wants with the thing it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Want {
    Press,
    Fill,
    See,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Match {
    // Its place in the list.
    One(usize),
    // They fit equally well. The largest that can be seen comes first.
    Several(Vec<usize>),
    None,
}

const KINDS: [(&str, Sort); 14] = [
    ("button", Sort::Button),
    ("tab", Sort::Button),
    ("menu", Sort::Button),
    ("link", Sort::Link),
    ("field", Sort::Field),
    ("box", Sort::Field),
    ("input", Sort::Field),
    ("choice", Sort::Check),
    ("checkbox", Sort::Check),
    ("switch", Sort::Check),
    ("picture", Sort::Picture),
    ("image", Sort::Picture),
    ("heading", Sort::Heading),
    ("section", Sort::Part),
];
const SMALL: [&str; 9] = ["the", "a", "an", "in", "on", "of", "at", "to", "for"];
const ENOUGH: f32 = 55.0;
// Two things closer together than this are equally good.
const CLOSE: f32 = 6.0;

struct Asked {
    whole: String,
    words: Vec<String>,
    kind: Option<Sort>,
}

// "the button Start a plan" asks for a button called "start a plan".
fn asked(what: &str) -> Asked {
    let mut words: Vec<String> = plain(what).split(' ').map(String::from).collect();
    if words.len() > 1 && words[0] == "the" {
        words.remove(0);
    }
    let kind_of = |w: Option<&String>| {
        KINDS
            .iter()
            .find(|(k, _)| Some(*k) == w.map(String::as_str))
    };
    let mut kind = None;
    if words.len() > 1 {
        if let Some((_, k)) = kind_of(words.first()) {
            kind = Some(*k);
            words.remove(0);
        } else if let Some((_, k)) = kind_of(words.last()) {
            kind = Some(*k);
            words.pop();
        }
    }
    Asked {
        whole: words.join(" "),
        words: words
            .into_iter()
            .filter(|w| !SMALL.contains(&w.as_str()))
            .collect(),
        kind,
    }
}

// What is named, without "the" and "button".
pub fn bare(what: &str) -> String {
    asked(what).whole
}

fn close(name: &str, a: &Asked) -> f32 {
    if name.is_empty() || a.whole.is_empty() {
        return 0.0;
    }
    if name == a.whole {
        return 100.0;
    }
    // The longer the rest, the less it is meant.
    let rest = |long: &str, short: &str| 1.0 - short.len() as f32 / long.len() as f32;
    let parts: Vec<&str> = name.split(' ').collect();
    if format!(" {name} ").contains(&format!(" {} ", a.whole)) {
        return 90.0 - 25.0 * rest(name, &a.whole);
    }
    let hit = a
        .words
        .iter()
        .filter(|w| parts.contains(&w.as_str()))
        .count();
    if a.words.is_empty() || hit < a.words.len() {
        return 0.0;
    }
    75.0 - 20.0 * rest(name, &a.words.join(" "))
}

fn fits(t: &Thing, a: &Asked, want: Want) -> f32 {
    let fields = t
        .field
        .as_ref()
        .map(|f| f.called.as_str())
        .unwrap_or_default();
    let called = fields.split(" | ").map(|c| close(&plain(c), a) - 2.0);
    let score = called.fold(close(&plain(&t.name), a), f32::max);
    if score < ENOUGH - 10.0 {
        return 0.0;
    }
    let kind = a
        .kind
        .map_or(0.0, |k| if k == t.sort { 12.0 } else { -12.0 });
    let use_of = match want {
        Want::Press if t.usable() => 12.0,
        Want::Fill if t.sort == Sort::Field => 12.0,
        Want::Fill => return 0.0,
        _ => 0.0,
    };
    score + kind + use_of
}

// Looks for what a step names among the things that are there.
pub fn find(things: &[Thing], what: &str, want: Want, size: [f32; 2]) -> Match {
    let a = asked(what);
    let mut all: Vec<(usize, f32)> = things
        .iter()
        .enumerate()
        .map(|(i, t)| (i, fits(t, &a, want)))
        .filter(|(_, s)| *s >= ENOUGH)
        .collect();
    let top = all.iter().map(|(_, s)| *s).fold(0.0, f32::max);
    all.retain(|(_, s)| *s > top - CLOSE);
    // What can be seen now is meant rather than what cannot.
    if all.iter().any(|(i, _)| things[*i].shown(size) > 0.5) {
        all.retain(|(i, _)| things[*i].shown(size) > 0.5);
    }
    let large = |i: usize| things[i].at[2] * things[i].at[3];
    all.sort_by(|a, b| large(b.0).total_cmp(&large(a.0)));
    match all[..] {
        [] => Match::None,
        [(one, _)] => Match::One(one),
        _ => Match::Several(all.into_iter().map(|(i, _)| i).collect()),
    }
}

// The names somebody could have meant, for a message.
pub fn some(things: &[Thing], want: Want, size: [f32; 2]) -> String {
    let fits = |t: &&Thing| match want {
        Want::Fill => t.sort == Sort::Field,
        Want::Press => t.usable(),
        Want::See => t.sort != Sort::Words,
    };
    let mut names: Vec<String> = Vec::new();
    let seen = things.iter().filter(fits).filter(|t| t.shown(size) > 0.5);
    for t in seen.filter(|t| !t.name.is_empty()) {
        let name = format!("\"{}\"", t.name.chars().take(40).collect::<String>());
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names.truncate(12);
    names.join(", ")
}

#[cfg(test)]
#[path = "names_tests.rs"]
mod tests;
