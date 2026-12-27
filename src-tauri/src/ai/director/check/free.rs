use super::{during, meet};
use crate::ai::director::draft::time::{say, Clock};
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::screen::shots::framing::into;
use crate::ai::screen::Area;
use crate::edit::look::Look;
use crate::edit::model::EditDoc;
use crate::edit::words::place::Hold;
use crate::edit::words::Words;
use crate::export::looks::ink::free::measure::{area, reading};
use crate::export::looks::ink::free::Ground;

// Less than this of a text under another one, or for a shorter time, is not noticed.
const OVER: f32 = 0.12;
const GLIMPSE_MS: u32 = 80;

// The words of a free text without the signs that only shape them.
pub fn said(w: &Words) -> String {
    w.text.replace('*', "")
}

// For measuring a text it is enough to know the shape of what it lies on.
fn ground(w: &Words) -> Ground {
    const WIDE: [f32; 2] = [1920.0, 1080.0];
    Ground::flat(w, WIDE, WIDE)
}

fn texts(doc: &EditDoc) -> impl Iterator<Item = (&Look, &Words)> {
    let looks = doc.looks.iter().filter(|k| !k.whole);
    let with = looks.filter_map(|k| Some((k, k.words.as_deref()?)));
    with.filter(|(_, w)| !w.text.trim().is_empty())
}

// Letters that are still flying, blurred or half gone cannot be read, however long the block is.
pub fn hard_to_read(doc: &EditDoc, clock: &Clock) -> Vec<String> {
    let line = |(k, w): (&Look, &Words)| {
        let len = (k.end_ms - k.start_ms) as f32 / 1000.0;
        let r = reading(w, &ground(w), len);
        let shown = clock.shown_ms(k.start_ms, k.end_ms) as f32 / 1000.0;
        let clear = r.clear * shown / len.max(0.001);
        let long_enough = clear >= r.needs || shown <= 0.0;
        (!long_enough).then(|| {
            format!(
                "{} (\"{}\") stands still and clear for only {} s, reading it takes about {} s. Let it come faster, leave later or make it longer.",
                k.id,
                said(w).replace('\n', " "),
                say((clear * 1000.0) as u32),
                say((r.needs * 1000.0) as u32)
            )
        })
    };
    texts(doc).filter_map(line).collect()
}

pub fn out_of_the_picture(w: &Workspace) -> Vec<String> {
    let line = |(k, w): (&Look, &Words)| {
        let len = (k.end_ms - k.start_ms) as f32 / 1000.0;
        let [l, t, r, b] = area(w, &ground(w), len);
        let out = l < -0.005 || t < -0.005 || r > 1.005 || b > 1.005;
        out.then(|| {
            format!(
                "{} (\"{}\") runs out of the picture. Make it smaller or move it.",
                k.id,
                said(w).replace('\n', " ")
            )
        })
    };
    // Words that an effect bends or repeats may leave the picture on purpose.
    let plain = texts(&w.draft).filter(|(k, _)| k.made.is_none());
    plain.filter_map(line).collect()
}

// The box of a text in the finished picture.
fn stands(w: &mut Workspace, k: &Look, words: &Words) -> Area {
    let len = (k.end_ms - k.start_ms) as f32 / 1000.0;
    let [l, t, r, b] = area(words, &ground(words), len);
    match words.spot.hold {
        Hold::Window => into(&Area::to(l, t, r, b), &w.window(k.start_ms)),
        _ => Area::to(l, t, r, b),
    }
}

// One text that is still there when the next one comes up in the same place.
pub fn over_each_other(w: &mut Workspace, clock: &Clock) -> Vec<String> {
    let doc = w.draft.clone();
    // A flat ground hides what lies below it, and an effect may move the letters anywhere.
    let plain = texts(&doc).filter(|(k, words)| k.made.is_none() && words.behind.tone.is_none());
    let mut all: Vec<(&Look, Area)> = plain.map(|(k, words)| (k, stands(w, k, words))).collect();
    all.sort_by_key(|(k, _)| k.start_ms);
    let pairs = (0..all.len()).flat_map(|i| (i + 1..all.len()).map(move |j| (i, j)));
    let line = |(i, j): (usize, usize)| {
        let ((old, x), (new, y)) = (all[i], all[j]);
        let both = meet((old.start_ms, old.end_ms), (new.start_ms, new.end_ms))?;
        let over = x.meet(&y).size() / x.size().min(y.size()).max(1e-6);
        (over > OVER && clock.shown_ms(both.0, both.1) > GLIMPSE_MS).then(|| {
            format!(
                "{} and {} lie over each other {}. Let {0} end before {1} comes, or give them places of their own.",
                old.id,
                new.id,
                during(both)
            )
        })
    };
    pairs.filter_map(line).collect()
}

// A flat ground hides the recording: a click under it is never seen.
pub fn covering(w: &Workspace, clock: &Clock) -> Vec<String> {
    let clicks = || w.take.clicks().into_iter().map(|c| c.t_ms);
    let line = |k: &Look| {
        let words = k.words.as_deref().map(|w| w.behind.tone.is_some());
        let drawn = k.art.as_deref().map(|a| a.behind.hides());
        words.or(drawn).filter(|v| *v)?;
        let seen = |t: &u32| clock.shown_ms(*t, t + 1) > 0;
        let at = |t: &u32| meet((k.start_ms, k.end_ms), (*t, t + 1)).is_some();
        let hidden = clicks().filter(at).filter(seen).count();
        (hidden > 0).then(|| {
            format!(
                "{} covers the picture {} while there {} on the recording. Move it to a moment where nothing is shown.",
                k.id,
                during((k.start_ms, k.end_ms)),
                match hidden {
                    1 => "is a click".to_string(),
                    n => format!("are {n} clicks"),
                }
            )
        })
    };
    w.draft
        .looks
        .iter()
        .filter(|k| !k.whole)
        .filter_map(line)
        .collect()
}
