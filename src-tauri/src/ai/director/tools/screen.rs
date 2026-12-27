use super::{Reply, Tool};
use crate::ai::director::draft::blocks::area;
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::ops::kinds::{must, Kind};
use crate::ai::director::ops::read::Args;
use crate::ai::screen::shots::framing::Shot;
use crate::ai::screen::{Area, Sort, Thing};

const MOST: usize = 60;
const MOST_CUTS: usize = 3;

pub const LOOK_AT_SCREEN: Tool = Tool {
    name: "look_at_screen",
    title: "Finding things on the screen",
    say: "Everything on the recorded screen at one moment, as a list: surfaces (cards, buttons, rows, bars), pictures (charts, photos) and words, each with its exact box, and the plain parts where nothing is, for words of your own. Take the box of a zoom, a highlight or any other effect from here instead of guessing it from a picture. It costs no picture. The words are read by a machine, so a sign may be wrong: before you repeat one in a title, compare it with the picture.",
    timed: true,
    fields: &[must("at", Kind::At, "")],
    run: look,
};

pub fn place(a: &Area) -> String {
    area(&[a.x.max(0.0), a.y.max(0.0), a.w, a.h])
}

// A thing as it is said to the model: what it is, what stands on it, and its box.
pub fn say_thing(t: &Thing) -> String {
    let what = match (t.sort, t.name.is_empty()) {
        (Sort::Words, true) => "a part".to_string(),
        (Sort::Words, false) => format!("\"{}\"", t.name),
        (Sort::Panel, true) => "a surface".to_string(),
        (Sort::Panel, false) => format!("the surface \"{}\"", t.name),
        (Sort::Picture, true) => "a picture".to_string(),
        (Sort::Picture, false) => format!("the picture with \"{}\"", t.name),
    };
    format!("{what} {}", place(&t.at))
}

// What a zoom shows, and what its edge runs through.
pub fn say_shot(s: &Shot) -> String {
    let sees = s.sees.meet(&crate::ai::screen::ALL);
    let mut out = format!("shows {}", place(&sees));
    if s.cuts.is_empty() {
        return out;
    }
    let cut: Vec<String> = s.cuts.iter().take(MOST_CUTS).map(say_thing).collect();
    out += &format!(", its edge runs through {}", cut.join(" and "));
    out
}

fn look(w: &mut Workspace, a: &Args) -> Result<Reply, String> {
    let s = w.screen(a.ms("at").unwrap_or(0));
    if s.things.is_empty() {
        return Ok(Reply::text(
            "Nothing with a clear edge was found. Look at the picture itself with see.",
        ));
    }
    let list = |sort: Sort| {
        let mut all: Vec<&Thing> = s.things.iter().filter(|t| t.sort == sort).collect();
        all.sort_by(|a, b| b.at.size().total_cmp(&a.at.size()));
        all.into_iter()
            .take(MOST)
            .map(say_thing)
            .collect::<Vec<_>>()
    };
    let mut lines = list(Sort::Panel);
    lines.extend(list(Sort::Picture));
    lines.extend(list(Sort::Words));
    let plain: Vec<String> = s.plain.iter().map(place).collect();
    if !plain.is_empty() {
        lines.push(format!("Plain, nothing there: {}", plain.join(", ")));
    }
    Ok(Reply::text(lines.join("\n")))
}
