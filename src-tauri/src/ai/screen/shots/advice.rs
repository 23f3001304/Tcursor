use super::framing::{frame, CLOSEST, LEAST};
use crate::ai::screen::{Area, Thing};

// One click and what came of it.
#[derive(Clone, Debug)]
pub struct Happening {
    pub at: u32,
    pub on: Option<Thing>,
    // What looks different afterwards, largest first, without the thing that was clicked.
    pub changed: Vec<Thing>,
    // When the change is over.
    pub done: u32,
}

// Where the camera would stay, and for how long.
#[derive(Clone, Debug, PartialEq)]
pub struct Stay {
    pub from: u32,
    pub to: u32,
    pub on: Area,
}

// The camera is there this long before the click, counted with its way.
const EARLY_MS: u32 = 1_100;
// How long a result stands before the camera leaves it.
const READ_MS: u32 = 1_600;
// Less than this between two stays, and it travels on instead of going out.
const JOIN_MS: u32 = 1_800;
const SHORTEST_MS: u32 = 1_200;
// A change that covers this much is a new page, which is shown whole.
const PAGE: f32 = 0.4;
const CALM: f32 = 0.85;

impl Happening {
    pub fn all(&self) -> Option<Area> {
        let parts = self.on.iter().chain(&self.changed).map(|t| t.at);
        parts.reduce(|a, b| a.with(&b))
    }

    pub fn new_page(&self) -> bool {
        self.changed.iter().map(|t| t.at.size()).sum::<f32>() > PAGE
    }
}

// A quiet camera for a recording: close where a click and its result fit in one picture, first on the
// click and then on its result where they do not, and wide where the whole page changes.
pub fn camera(all: &[Happening], window: &Area, dur_ms: u32) -> Vec<Stay> {
    let worth = |on: &Area| frame(on, window, &[], CLOSEST).is_some_and(|s| s.scale >= LEAST);
    let mut out: Vec<Stay> = Vec::new();
    for (i, h) in all.iter().enumerate() {
        let next = all.get(i + 1).map_or(dur_ms, |n| n.at);
        let end = (h.done + READ_MS).min(next.saturating_sub(200)).min(dur_ms);
        let from = h.at.saturating_sub(EARLY_MS);
        let Some(both) = h.all() else { continue };
        if worth(&both) {
            out.push(Stay {
                from,
                to: end,
                on: both,
            });
            continue;
        }
        if let Some(on) = h.on.as_ref().filter(|t| worth(&t.at)) {
            out.push(Stay {
                from,
                to: h.at + 150,
                on: on.at,
            });
        }
        let result = h.changed.iter().find(|t| worth(&t.at));
        if let Some(t) = result.filter(|_| !h.new_page()) {
            out.push(Stay {
                from: h.at + 150,
                to: end,
                on: t.at,
            });
        }
    }
    out.retain(|s| s.to > s.from);
    for i in 1..out.len() {
        let (a, b) = (out[i - 1].to, out[i].from);
        if b < a + JOIN_MS {
            out[i - 1].to = b.max(out[i - 1].from);
        }
    }
    out.retain(|s| s.to >= s.from + SHORTEST_MS.min(1_000));
    calm(out, |on| {
        frame(on, window, &[], CLOSEST).map_or(1.0, |s| s.scale)
    })
}

// Two stays that fit in one picture nearly as close are one: the camera rests instead of hopping about.
fn calm(stays: Vec<Stay>, scale: impl Fn(&Area) -> f32) -> Vec<Stay> {
    let mut out: Vec<Stay> = Vec::new();
    for s in stays {
        if let Some(last) = out.last_mut().filter(|l| l.to == s.from) {
            let both = last.on.with(&s.on);
            if scale(&both) >= CALM * scale(&last.on).min(scale(&s.on)) {
                (last.to, last.on) = (s.to, both);
                continue;
            }
        }
        out.push(s);
    }
    out
}

#[cfg(test)]
#[path = "advice_tests.rs"]
mod tests;
