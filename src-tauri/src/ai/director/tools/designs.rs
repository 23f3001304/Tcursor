use super::{Reply, Tool};
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::library::{entry, find, library, mixed, Entry, Sort, SORTS};
use crate::ai::director::ops::kinds::{may, Kind};
use crate::ai::director::ops::near::or_near;
use crate::ai::director::ops::read::Args;
use serde_json::json;

const MOST: usize = 6;

pub const FIND_DESIGN: Tool = Tool {
    name: "find_design",
    title: "Looking for a form",
    say: "The design library: forms of infographics, layouts of a page, treatments of the surface and movements of a \
          whole picture. Ask with the question the picture answers, such as \"where do users drop off\", and get the six that \
          fit best. Then give `key` and get the complete drawing for the op `graphic`. Several keys with commas, one \
          of each kind, come back mixed into one drawing.",
    timed: false,
    fields: &[
        may("words", Kind::Words(160), "What the picture has to say, in English."),
        may("kind", Kind::Pick(&SORTS), ""),
        may("key", Kind::Words(160), "One key, or \"form, layout, treatment, movement\"."),
    ],
    run,
};

fn run(_: &mut Workspace, a: &Args) -> Result<Reply, String> {
    if let Some(keys) = a.text("key") {
        return whole(&keys).map(Reply::text);
    }
    let words = a.text("words").unwrap_or_default();
    let sort = a.text("kind").and_then(|k| Sort::named(&k));
    if words.is_empty() && sort.is_none() {
        return Err("Give `words`, `kind` or `key`".into());
    }
    let found = if words.is_empty() {
        library().iter().filter(|e| Some(e.kind) == sort).collect()
    } else {
        find(&words, sort, MOST)
    };
    if found.is_empty() {
        return Err(format!(
            "Nothing fits \"{words}\". Ask with the question, or with what the data is"
        ));
    }
    let short = words.is_empty();
    let all: Vec<String> = found
        .iter()
        .map(|e| if short { name(e) } else { line(e) })
        .collect();
    Ok(Reply::text(all.join("\n")))
}

fn name(e: &&Entry) -> String {
    format!("{}: {}", e.key, e.name)
}

fn line(e: &Entry) -> String {
    let wrong = if e.wrong.is_empty() {
        String::new()
    } else {
        format!(" Not for {}.", e.wrong)
    };
    let sort = e.kind.name();
    format!(
        "{} ({sort}, {}): {}. {}{wrong}",
        e.key, e.family, e.name, e.good
    )
}

fn named(key: &str) -> Result<&'static Entry, String> {
    entry(key).ok_or_else(|| {
        let all = library().iter().map(|e| e.key.as_str());
        format!("There is no design \"{key}\".{}", or_near(key, all))
    })
}

fn whole(keys: &str) -> Result<String, String> {
    let keys = keys.split(',').map(str::trim).filter(|k| !k.is_empty());
    let all = keys.map(named).collect::<Result<Vec<_>, _>>()?;
    let mut said: Vec<String> = all.iter().map(|e| line(e)).collect();
    said.extend(all.iter().flat_map(|e| told(e)));
    if let [one] = all[..] {
        if one.is_whole() {
            let op = json!({"do": "graphic", "from": 0, "to": one.secs, "art": one.art()});
            said.push(format!(
                "Ready for the op, with your own words and rows:\n{op}"
            ));
            return Ok(said.join("\n"));
        }
        said.extend(laid(one));
        return Ok(said.join("\n"));
    }
    let secs = all.iter().map(|e| e.secs).fold(0.0, f32::max);
    said.push(format!(
        "Ready for the op, with your own words and rows. It wants about {secs} s."
    ));
    said.push(json!({"do": "graphic", "from": 0, "to": secs, "art": mixed(&all)?}).to_string());
    Ok(said.join("\n"))
}

// A treatment or a movement alone: what it changes in a drawing.
fn laid(e: &Entry) -> Vec<String> {
    let of = [
        ("Lay this over the `art` of a graphic", e.art()),
        ("Lay this over each of its pictures", &e.photo),
        (
            "Over each picture, in a group with its box and `clip`",
            &e.veil,
        ),
        ("Below all its parts", &e.under),
        ("Above all its parts", &e.top),
        (
            "Give each of its parts this `come`, each `step` seconds after the one before",
            &e.each,
        ),
    ];
    let there = of.iter().filter(|(_, v)| v.is_object() || v.is_array());
    let mut all: Vec<String> = there.map(|(what, v)| format!("{what}: {v}")).collect();
    all.push(format!("Or mix it: key \"towers, two-thirds, {}\"", e.key));
    all
}

// What else one has to know of an entry that is taken.
fn told(e: &Entry) -> Vec<String> {
    let mut all = Vec::new();
    let holes: Vec<String> = e
        .holes
        .iter()
        .map(|(id, what)| format!("{id}: {what}"))
        .collect();
    if !holes.is_empty() {
        all.push(format!(
            "Places of {}: {}. Tall: {}",
            e.key,
            holes.join("; "),
            e.tall
        ));
    }
    if !e.carry.is_empty() {
        all.push(format!(
            "To carry into the next picture: the part \"{}\".",
            e.carry
        ));
    }
    if !e.like.is_empty() {
        all.push(format!(
            "The ready-made graphic \"{}\" tells the same in more beats.",
            e.like
        ));
    }
    all
}

#[cfg(test)]
#[path = "designs_tests.rs"]
mod tests;
