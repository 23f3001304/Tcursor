use super::draft::blocks::{blocks, Block, BlockKind};
use super::draft::time::say;
use super::draft::workspace::Workspace;
use crate::edit::look::{Look, LookValue};
use crate::edit::model::EditDoc;
use crate::export::looks::catalog::{entry, Kind, Place};

mod carried;
mod crowd;
mod cuts;
mod drawn;
mod example;
mod free;
mod heard;
mod pace;
mod plain;
mod rhythm;
mod scenes;
mod sheets;
pub mod sketched;
pub mod voice;
mod zooms;

// Lines of one kind that are said out before the rest is only counted.
const MOST_LINES: usize = 5;

pub fn check(w: &mut Workspace) -> Vec<String> {
    let (clock, all) = (w.clock(), blocks(&w.draft));
    let shots = w.shots();
    let missed = zooms::missed(w, &shots);
    let rhythm = rhythm::rhythm(w);
    let halfway = cuts::halfway(w);
    let over = free::over_each_other(w, &clock);
    let moments = w.moments();
    let looks = &w.draft.looks;
    [
        pace::gone(&all, &clock),
        pace::unread(&words(&w.draft), &clock),
        free::hard_to_read(&w.draft, &clock),
        free::out_of_the_picture(w),
        free::covering(w, &clock),
        over,
        drawn::too_short(&w.draft, &clock),
        drawn::too_long(&w.draft, &clock),
        drawn::too_small(&w.draft),
        drawn::two_at_once(&w.draft, &clock),
        carried::lost(&w.draft),
        carried::nothing(&w.draft),
        example::left(&w.draft),
        pace::cut_words(&w.draft),
        scenes::empty(&w.draft),
        plain::window_only(&w.draft, &clock),
        sketched::missing(w),
        rhythm,
        halfway,
        cuts::flashes(looks, &clock),
        crowd::one_change(looks),
        crowd::moving_words(&words(&w.draft), looks),
        crowd::captioned(&w.draft),
        crowd::two_cameras(&all, looks),
        crowd::too_much(&all, looks),
        crowd::many_changes(looks),
        zooms::cut_in_half(&shots),
        missed,
        zooms::restless(&w.draft.zooms, &clock),
        zooms::long(&w.draft.zooms, &clock),
        pace::dead(&moments, &all, &clock),
        voice::cut_off(&w.draft, &clock),
        voice::two_at_once(&w.draft, &clock),
        voice::unseen(&w.draft, &clock),
        voice::unsaid(&w.draft),
        heard::silent(&w.draft, &clock),
        heard::rattling(&w.draft, &clock),
    ]
    .into_iter()
    .flat_map(few)
    .collect()
}

fn few(mut lines: Vec<String>) -> Vec<String> {
    let more = lines.len().saturating_sub(MOST_LINES);
    lines.truncate(MOST_LINES);
    if more > 0 {
        lines.push(format!("and {more} more like the last one"));
    }
    lines
}

fn place(k: &Look) -> Option<Place> {
    entry(&k.look).map(|e| e.place)
}

fn called(k: &Look) -> String {
    format!("{} ({})", k.id, k.look)
}

fn meet(a: (u32, u32), b: (u32, u32)) -> Option<(u32, u32)> {
    let (from, to) = (a.0.max(b.0), a.1.min(b.1));
    (from < to).then_some((from, to))
}

// Words on the picture that somebody has to read, and for how long they stand there.
struct Words {
    id: String,
    span: (u32, u32),
    count: u32,
    first: String,
}

fn count(text: &str) -> u32 {
    text.split_whitespace().count() as u32
}

fn words(doc: &EditDoc) -> Vec<Words> {
    let new = |id: &str, span, text: String| Words {
        id: id.to_string(),
        span,
        count: count(&text),
        first: text.chars().take(30).collect(),
    };
    let texts = doc.texts.iter().map(|t| {
        let text = format!("{} {}", t.text, t.sub.as_deref().unwrap_or_default());
        new(&t.id, (t.start_ms, t.end_ms), text.trim().to_string())
    });
    let looks = doc.looks.iter().filter(|k| !k.whole);
    let looks = looks.filter_map(|k| {
        let e = entry(&k.look).filter(|e| e.place == Place::Words)?;
        let said = e.set.iter().filter(|s| s.kind == Kind::Words);
        let said: Vec<String> = said
            .filter_map(|s| match k.set.get(&s.key).unwrap_or(&s.first) {
                LookValue::Word(w) => Some(w.clone()),
                LookValue::Amount(_) => None,
            })
            .collect();
        Some(new(&k.id, (k.start_ms, k.end_ms), said.join(" ")))
    });
    let free = doc.looks.iter().filter_map(|k| {
        let said = free::said(k.words.as_deref()?);
        Some(new(&k.id, (k.start_ms, k.end_ms), said))
    });
    let all = texts.chain(looks).chain(free);
    all.filter(|w| w.count > 0).collect()
}

fn during((from, to): (u32, u32)) -> String {
    format!("from {} to {} s", say(from), say(to))
}

fn of(all: &[Block], kind: BlockKind) -> impl Iterator<Item = &Block> {
    all.iter().filter(move |b| b.kind == kind)
}

#[cfg(test)]
#[path = "check_tests.rs"]
mod tests;
