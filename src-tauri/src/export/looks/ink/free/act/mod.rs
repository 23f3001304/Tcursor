pub mod at;
pub mod ease;
pub mod play;
mod waves;

use super::set::{Bit, Set};
use crate::edit::words::motion::{Around, By, Order, Part, Step, Wave, What, Who};
use crate::edit::words::own::Play;
use crate::edit::words::Words;
use crate::export::looks::ink::kit::rnd;
use at::{At, REST};
use ease::ease;
use play::{Hand, Playing};
use waves::sway;

pub const KINDS: usize = 4;

// Where a letter is, and the word, the line and the text it belongs to: by `By`.
pub type Four = [At; KINDS];

pub fn place(b: &Bit, by: By, i: usize) -> usize {
    match by {
        By::Letter => i,
        By::Word => b.word,
        By::Line => b.line,
        By::All => 0,
    }
}

// What is said, without its signs and in small letters, so that words can be told apart by it.
pub fn plain(word: &str) -> String {
    let letters = word.chars().filter(|c| c.is_alphanumeric());
    letters.flat_map(char::to_lowercase).collect()
}

// Whether letter `b` takes part, whose group is the one with this number.
pub fn takes(who: &Who, b: &Bit, nth: usize, first_word: usize, said: &[String]) -> bool {
    match who {
        Who::Part(Part::All) => true,
        Who::Part(Part::Accent) => b.accent,
        Who::Part(Part::Rest) => !b.accent,
        Who::Part(Part::Odd) => nth % 2 == 1,
        Who::Part(Part::Even) => nth % 2 == 0,
        Who::Words(all) => all.contains(&((b.word + first_word) as u32)),
        Who::Says(all) => said
            .get(b.word)
            .is_some_and(|s| all.iter().any(|w| plain(w) == *s)),
    }
}

fn turn(order: Order, i: usize, n: usize, nth: usize) -> f32 {
    let at = i as f32 / (n.max(2) - 1) as f32;
    let from_middle = (2.0 * at - 1.0).abs();
    match order {
        Order::First => at,
        Order::Last => 1.0 - at,
        Order::Middle if n < 2 => 0.0,
        Order::Middle => from_middle,
        Order::Edges => 1.0 - from_middle,
        Order::Chance => rnd(i + 1, 3.3 + nth as f32),
    }
}

// One step with its times on the clock of the text.
struct Move<'a> {
    step: &'a Step,
    from: f32,
    secs: f32,
    // When each letter sets off, for those that take part.
    starts: Vec<Option<f32>>,
    nth: usize,
}

// The whole movement of one text, or of one word when they come one by one.
pub struct Score<'a> {
    moves: Vec<Move<'a>>,
    // Each wave with the letters it moves.
    waves: Vec<(&'a Wave, Vec<bool>)>,
    plays: Vec<Playing>,
    pub hand: Hand,
    first: Vec<Four>,
    places: Vec<[usize; KINDS]>,
    // Whether the weight or the width of any letter ever changes, and whether its room does.
    pub recuts: bool,
    pub rooms: bool,
    pub first_word: usize,
    // When all of it has come in, and when it begins to leave.
    pub come: f32,
    pub go: f32,
    pub len: f32,
}

fn long(s: &Step) -> f32 {
    s.at + s.secs + s.spread
}

// How long the text needs to come in and to leave, in seconds.
pub fn needs(w: &Words) -> [f32; 2] {
    [false, true].map(|end| {
        let of = w.steps.iter().filter(|s| s.end == end);
        of.map(long).fold(0.0, f32::max)
    })
}

fn recuts(w: &Words) -> bool {
    let mut poses = std::iter::once(&w.from).chain(w.steps.iter().map(|s| &s.to));
    let written = |p: &Play| !p.weight.trim().is_empty() || !p.width.trim().is_empty();
    poses.any(|p| p.weight != 0.0 || p.width != 0.0)
        || w.waves
            .iter()
            .any(|v| matches!(v.what, What::Weight | What::Width))
        || w.play.iter().any(written)
}

fn rooms(w: &Words) -> bool {
    let mut poses = std::iter::once(&w.from).chain(w.steps.iter().map(|s| &s.to));
    poses.any(|p| p.room != 1.0)
        || w.waves.iter().any(|v| v.what == What::Room)
        || w.play.iter().any(|p| !p.room.trim().is_empty())
}

impl<'a> Score<'a> {
    pub fn of(w: &'a Words, set: &Set, len: f32, first_word: usize) -> Score<'a> {
        let [come, go] = needs(w);
        // In a block that is too short everything is quicker.
        let k = (len / (come + go).max(1e-3)).min(1.0);
        let mut steps: Vec<(f32, usize, &Step)> = Vec::new();
        for (nth, s) in w.steps.iter().enumerate() {
            let from = if s.end { len - long(s) * k } else { s.at * k };
            steps.push((from, nth, s));
        }
        steps.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let bits = || set.bits.iter().enumerate();
        let said = &set.said[..];
        let count = |by: By| bits().map(|(i, b)| place(b, by, i) + 1).max().unwrap_or(0);
        let moves: Vec<Move> = steps
            .into_iter()
            .map(|(from, nth, s)| {
                let mut seen = vec![None; count(s.by)];
                let mut many = 0;
                let own = bits().map(|(i, b)| {
                    let at = place(b, s.by, i);
                    if !takes(&s.who, b, at, first_word, said) {
                        return None;
                    }
                    let i = seen[at].get_or_insert_with(|| {
                        many += 1;
                        many - 1
                    });
                    Some(*i)
                });
                let own: Vec<Option<usize>> = own.collect();
                let start = |i: usize| from + s.spread * k * turn(s.order, i, many, nth);
                Move {
                    step: s,
                    from,
                    secs: (s.secs * k).max(1e-3),
                    starts: own.into_iter().map(|i| i.map(start)).collect(),
                    nth,
                }
            })
            .collect();
        let ends = |m: &Move| m.from + m.secs + m.step.spread * k;
        let first = moves.iter().find(|m| !m.step.end);
        let mut out = Score {
            come: first.map_or(0.0, ends),
            go: moves
                .iter()
                .filter(|m| m.step.end)
                .map(|m| m.from)
                .fold(len, f32::min),
            waves: w
                .waves
                .iter()
                .map(|v| {
                    let on = |(i, b)| takes(&v.who, b, place(b, v.by, i), first_word, said);
                    (v, bits().map(on).collect())
                })
                .collect(),
            plays: w
                .play
                .iter()
                .map(|p| {
                    let place: Vec<usize> = bits().map(|(i, b)| place(b, p.by, i)).collect();
                    let on = |(i, b)| takes(&p.who, b, place[i], first_word, said);
                    Playing::of(
                        p,
                        set,
                        first_word,
                        &bits().map(on).collect::<Vec<_>>(),
                        &place,
                    )
                })
                .collect(),
            hand: Hand::default(),
            first: Vec::new(),
            places: Vec::new(),
            recuts: recuts(w),
            rooms: rooms(w),
            first_word,
            moves,
            len,
        };
        for (i, b) in set.bits.iter().enumerate() {
            let all = [By::Letter, By::Word, By::Line, By::All].map(|by| place(b, by, i));
            out.places.push(all);
            out.first.push(out.begins(w, i, &all));
        }
        out
    }

    // Before the first step that takes a letter in. One that no step takes in is there from the start.
    fn begins(&self, w: &Words, i: usize, places: &[usize; KINDS]) -> Four {
        let mut out = [REST; KINDS];
        let own = |m: &&Move| !m.step.end && m.starts[i].is_some();
        if let Some(m) = self.moves.iter().find(own) {
            let by = m.step.by as usize;
            out[by] = At::of(&w.from, m.step.around, places[by], 0);
        }
        out
    }

    // Where letter `i` and what it belongs to are after `t` seconds.
    pub fn at(&self, i: usize, t: f32) -> Four {
        let mut out = self.first[i];
        for m in &self.moves {
            let Some(from) = m.starts[i].filter(|from| t > *from) else {
                continue;
            };
            let (p, by) = (ease(m.step.ease, (t - from) / m.secs), m.step.by as usize);
            for (kind, at) in out.iter_mut().enumerate() {
                if kind != by {
                    *at = at.mix(&REST, p.min(1.0));
                }
            }
            let around = m.step.around;
            let to = At::of(&m.step.to, around, self.places[i][by], m.nth + 1);
            out[by] = out[by].mix(&to, p);
        }
        for (w, _) in self.waves.iter().filter(|(_, on)| on[i]) {
            let by = w.by as usize;
            if w.around != Around::Middle && out[by].0[at::PIVOT..at::PIVOT + 2] == [0.0; 2] {
                out[by].0[at::PIVOT..at::PIVOT + 2].copy_from_slice(&at::pivot(w.around));
            }
            sway(&mut out[by], w, self.places[i][by], t);
        }
        let plays = self.plays.iter();
        plays.for_each(|p| p.onto(&mut out, i, t, self.len, &self.hand));
        out
    }
}

#[cfg(test)]
#[path = "act_tests.rs"]
mod tests;
