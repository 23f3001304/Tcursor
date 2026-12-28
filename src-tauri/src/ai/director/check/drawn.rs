use super::during;
use super::sheets::{sheets, Sheet};
use crate::ai::director::draft::time::{say, Clock};
use crate::edit::art::braces::{bits, Bit};
use crate::edit::art::num::Num;
use crate::edit::art::part::chart::{Chart, Plot};
use crate::edit::art::part::kinds::Kind;
use crate::edit::art::part::moves::{How, Move};
use crate::edit::art::part::Part;
use crate::edit::art::row::Row;
use crate::edit::art::{Art, Fit, SHORT};
use crate::edit::look::Look;
use crate::edit::model::EditDoc;
use crate::export::looks::ink::art::GROWS;
use std::collections::BTreeSet;

// Letters lower than this, in pixels of a picture 1080 high, are not read on a phone or in a small player.
const LEAST: f32 = 20.0;
const RESTS: f32 = 1.6;
// Letters lower than this, in the same pixels, are looked at and not read word by word.
const SMALL: f32 = 58.0;
// A list with more words than this is skimmed.
const SKIMS: usize = 8;
// Less than this and even somebody quick has to give up; the guide asks for more.
const PER_WORD: f32 = 0.3;
const PER_MARK: f32 = 0.4;
// Letters lower than this share of the sheet's shorter side name a source. Who wants to read it stops the film.
const FINE: f32 = 0.026;
// After this long without any movement a picture is a slide.
const SLIDE: f32 = 4.5;

fn drawings(doc: &EditDoc) -> impl Iterator<Item = (&Look, &Art)> {
    let looks = doc.looks.iter().filter(|k| !k.whole);
    looks.filter_map(|k| Some((k, k.art.as_deref()?)))
}

fn over_time(art: &Art, c: &Plot) -> bool {
    let one = |r: &Row| r.more.is_empty();
    matches!(c.kind, Chart::Lines | Chart::Area) && art.table(&c.data).iter().all(one)
}

fn plain(text: &str) -> usize {
    let bare = bits(text).into_iter().filter_map(|b| match b {
        Bit::Plain(p) => Some(p),
        Bit::Inside(_) => None,
    });
    bare.collect::<String>().split_whitespace().count()
}

// How many words there are to read, and how many marks and figures to take in. The small writing of an interface
// is looked at, but not read word by word.
fn load(art: &Art) -> (usize, usize) {
    let all = sheets(art).into_iter().map(|s| load_of(&s));
    all.fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
}

fn load_of(&Sheet { art, k, .. }: &Sheet) -> (usize, usize) {
    let (mut words, mut marks) = (0, 0);
    let small = |p: &Part| {
        let size = p.size.as_ref().and_then(Num::fixed);
        size.is_some_and(|s| s * k < SMALL)
    };
    let read_of = |small: bool, n: usize| if small { n.div_ceil(3) } else { n };
    // What is typed and then sent, or said again in another colour, is read once.
    let mut read = BTreeSet::new();
    let short = match art.fit {
        Fit::Page => SHORT,
        _ => art.size[0].min(art.size[1]),
    };
    let fine = |p: &Part| matches!(p.size, Some(Num::Is(v)) if v < short * FINE);
    for p in art.all() {
        match (p.kind, &p.chart) {
            (Kind::Words, _) if fine(p) || !read.insert(p.text.as_str()) => {}
            (Kind::Words, _) => {
                words += read_of(small(p), plain(&p.text));
                marks += p.text.contains('>') as usize;
            }
            // The periods along an axis are not read one by one.
            (Kind::Chart, Some(c)) if over_time(art, c) => marks += 2,
            (Kind::Chart, Some(c)) => marks += art.table(&c.data).len().min(8),
            _ => {}
        }
    }
    // The words of a row are as large as the part that says them.
    let tiny = |what: &str| {
        let all = art.all();
        let mut says = all.iter().filter(|p| p.text.contains(what)).peekable();
        says.peek().is_some() && says.all(|p| small(p))
    };
    let [name, note] = ["{name}", "{note}"].map(tiny);
    // In a chart that is about some of its rows, the names of the others are not read.
    let about = |table: &String, r: &Row| {
        let plots = art.all().into_iter().filter_map(|p| p.chart.as_ref());
        let mut plots = plots.filter(|c| c.data == *table && !c.focus.is_empty());
        plots.all(|c| c.focus.contains(&r.name))
    };
    let said = |table: &String, rows: &Vec<Row>| -> usize {
        let of = |r: &Row| read_of(name, plain(&r.name)) + read_of(note, plain(&r.note));
        let own = rows.iter().filter(|r| about(table, r));
        let all: usize = own.take(12).map(of).sum();
        all.min(SKIMS) + all.saturating_sub(SKIMS) / 2
    };
    let axis = |name: &String| {
        let plots = art.all().into_iter().filter_map(|p| p.chart.as_ref());
        plots
            .into_iter()
            .any(|c| c.data == *name && over_time(art, c))
    };
    let tables = art.data.iter().filter(|(name, _)| !axis(name));
    (
        words + tables.map(|(name, rows)| said(name, rows)).sum::<usize>(),
        marks,
    )
}

// When the last of it has come.
fn there(art: &Art) -> f32 {
    let all = sheets(art).into_iter().map(|s| s.late + there_of(s.art));
    all.fold(0.0, f32::max)
}

fn there_of(art: &Art) -> f32 {
    fn last(parts: &[Part], art: &Art, late: f32) -> f32 {
        let one = |p: &Part| {
            let n = match &p.many {
                Some(m) if m.data.is_empty() => m.n as usize,
                Some(m) => m.count(art.table(&m.data)),
                None => p.parts.len(),
            };
            let counts = p.kind == Kind::Chart || p.text.contains('>');
            let secs = |m: &Move| match counts && m.how != How::Draw {
                true => m.secs.max(GROWS),
                false => m.secs,
            };
            let of = |m: &Move| m.at.secs + secs(m) + m.each * (n.max(1) - 1) as f32;
            let pen = p.letters.star.as_ref().filter(|s| !s.mark.is_empty());
            let own = late + p.come.as_ref().map_or(0.0, of);
            let own = pen.map_or(own, |s| own.max(late + s.at.secs + s.secs));
            own.max(last(&p.parts, art, late))
        };
        parts.iter().map(one).fold(late, f32::max)
    }
    let whole = art.come.as_ref().map_or(0.0, |m| m.at.secs + m.secs);
    whole.max(last(&art.parts, art, 0.0))
}

pub fn too_short(doc: &EditDoc, clock: &Clock) -> Vec<String> {
    let line = |(k, art): (&Look, &Art)| {
        let shown = clock.shown_ms(k.start_ms, k.end_ms) as f32 / 1000.0;
        let (words, marks) = load(art);
        let come = there(art);
        let reads = words as f32 * PER_WORD + marks as f32 * PER_MARK;
        // What comes one after the other is read on the way.
        let needs = (come + RESTS).max(reads.min(12.0));
        (words + marks > 0 && shown > 0.0 && shown + 0.15 < needs).then(|| {
            format!(
                "{} (\"{}\") is on for {} s. The last of it has come after {} s and there are {words} words and {marks} marks in it, so give it about {} s, or let it come faster and say less.",
                k.id,
                art.say,
                say((shown * 1000.0) as u32),
                say((come * 1000.0) as u32),
                say((needs * 1000.0) as u32),
            )
        })
    };
    drawings(doc).filter_map(line).collect()
}

// When its numbers have stopped changing. Nothing for a drawing that goes on moving by itself.
pub fn settled(art: &Art) -> Option<f32> {
    let all = sheets(art).into_iter();
    all.map(|s| Some(s.late + settled_of(s.art)?))
        .try_fold(0.0, |a: f32, b| Some(a.max(b?)))
}

fn settled_of(art: &Art) -> Option<f32> {
    let goes_on = |f: &str| {
        f.split(|c: char| !c.is_alphanumeric())
            .any(|w| w == "t" || w == "left")
    };
    let stops = art.view.iter().map(|s| s.at.secs + s.secs);
    let led = art.beats.values().filter_map(|n| match n {
        Num::Keys(keys) => keys.last().map(|k| k.at.secs),
        _ => None,
    });
    let alive = |n: &Num| matches!(n, Num::Says(f) if goes_on(f));
    if art.beats.values().any(alive) {
        return None;
    }
    let mut last = stops.chain(led).fold(there_of(art), f32::max);
    for p in art.all() {
        let races = p.chart.as_ref().is_some_and(|c| c.kind == Chart::Race);
        if races || matches!(p.kind, Kind::Stage | Kind::Picture) {
            return None;
        }
        for (_, n, _, _) in p.clone().numbers() {
            match n {
                Num::Says(f) if goes_on(f) => return None,
                Num::Keys(keys) => last = keys.iter().map(|k| k.at.secs).fold(last, f32::max),
                _ => {}
            }
        }
    }
    Some(last)
}

pub fn too_long(doc: &EditDoc, clock: &Clock) -> Vec<String> {
    let line = |(k, art): (&Look, &Art)| {
        let shown = clock.shown_ms(k.start_ms, k.end_ms) as f32 / 1000.0;
        let still = shown - settled(art)?;
        (art.behind.hides() && still > SLIDE).then(|| {
            format!(
                "{} (\"{}\") fills the picture and stands still for {} s after the last of it has come. Let its things come at the pace at which they are read (a larger `each`), or end it sooner.",
                k.id,
                art.say,
                say((still * 1000.0) as u32)
            )
        })
    };
    drawings(doc).filter_map(line).collect()
}

pub fn too_small(doc: &EditDoc) -> Vec<String> {
    let line = |(k, art): (&Look, &Art)| {
        let small = |p: &&Part, k: f32| match (p.kind, &p.size) {
            (Kind::Words, Some(Num::Is(v))) => v * k < LEAST,
            _ => false,
        };
        let whole = sheets(art).into_iter().map(|s| {
            let all = s.art.all().into_iter().filter(|p| small(p, s.k));
            (s.k, all.map(|p| p.id.as_str()).collect::<Vec<&str>>())
        });
        let (k_unit, found) = whole.into_iter().find(|(_, found)| !found.is_empty())?;
        Some({
            format!(
                "{} (\"{}\"): the letters of {} are too small to read. Give them a size of at least {}, or make the sheet smaller.",
                k.id,
                art.say,
                found.join(", "),
                (LEAST / k_unit).ceil()
            )
        })
    };
    drawings(doc).filter_map(line).collect()
}

// Two drawings that both want the whole picture.
pub fn two_at_once(doc: &EditDoc, clock: &Clock) -> Vec<String> {
    let all: Vec<(&Look, &Art)> = drawings(doc).filter(|(_, a)| a.behind.hides()).collect();
    let pairs = (0..all.len()).flat_map(|i| (i + 1..all.len()).map(move |j| (i, j)));
    let line = |(i, j): (usize, usize)| {
        let (a, b) = (all[i].0, all[j].0);
        let both = super::meet((a.start_ms, a.end_ms), (b.start_ms, b.end_ms))?;
        (clock.shown_ms(both.0, both.1) > 80).then(|| {
            format!(
                "{} and {} both fill the picture {}. Only the upper one is seen.",
                a.id,
                b.id,
                during(both)
            )
        })
    };
    pairs.filter_map(line).collect()
}

#[cfg(test)]
#[path = "drawn_tests.rs"]
mod tests;
