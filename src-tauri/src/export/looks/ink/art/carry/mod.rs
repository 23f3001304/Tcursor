// A part goes on from the place that another one had at the end of the drawing before, or from the window. The old
// drawing is run once more for that: first to find out where its parts are, then to draw those that turn into others.
mod spot;

use super::live::Live;
use super::part::moved::Moved;
use super::stage::model;
use super::{fit, on_page};
use crate::edit::art::part::film::{film, Film};
use crate::edit::art::part::kinds::Kind;
use crate::edit::art::part::moves::{How, Move};
use crate::edit::art::part::Part;
use crate::edit::art::Art;
use crate::export::looks::core::clock::Clock;
use crate::export::looks::core::space::smooth;
use crate::export::looks::core::state::Now;
use crate::export::looks::ink::pen::turn::{of, Turn, STILL};
use crate::export::looks::ink::pen::Pen;
pub use spot::{on_way, Spot};
use std::cell::RefCell;
use std::collections::HashMap;

// Seconds in which the ground of the old drawing gives way, at the least and at the most.
const GROUND: (f32, f32) = (0.3, 1.0);
// The old drawing is looked at a little longer than anything travels, for the time a shutter is open.
const SPARE: f32 = 0.1;

pub type Spots = HashMap<String, Vec<Spot>>;

// What is asked of a drawing of which only some parts matter.
pub enum Only<'a> {
    // Where these are, copy by copy.
    Where(Vec<&'a str>, RefCell<Spots>),
    // One of them, its copies drawn somewhere else.
    Draw(&'a str, Vec<(usize, Spot)>),
}

impl Only<'_> {
    pub fn asks(&self, id: &str) -> bool {
        match self {
            Only::Where(ids, _) => ids.contains(&id),
            Only::Draw(one, _) => *one == id,
        }
    }
}

// The drawing before this one as it goes on running, and where those parts of it are that this one takes over.
pub struct Before<'a> {
    now: Now<'a>,
    at: Turn,
    aside: f32,
    spots: Spots,
}

// What ties the parts of a drawing to its neighbours.
#[derive(Default)]
pub struct Ties<'a> {
    // These stay to the end: the next drawing takes them over.
    pub kept: Vec<&'a str>,
    pub before: Option<Before<'a>>,
    // The recorded window, when this drawing lies on the picture itself.
    pub window: Option<Spot>,
    // Some of it turns into the window again at the end.
    pub home: bool,
    pub only: Option<&'a Only<'a>>,
}

// How far a part is on its way between its own place, at 1, and one or several others.
pub struct Trip<'a> {
    pub from: Vec<(usize, Spot)>,
    pub far: f32,
    // The part of the old drawing it was.
    pub was: Option<&'a str>,
}

pub fn holds(p: &Part, is: &impl Fn(&str) -> bool) -> bool {
    is(&p.id) || (p.kind == Kind::Group && p.parts.iter().any(|q| holds(q, is)))
}

// Whether a drawing has a part of this name that another one can go on from: one on its sheet or in a group there.
pub fn has(art: &Art, id: &str) -> bool {
    art.parts.iter().any(|p| holds(p, &|own| own == id))
}

fn carried(m: &Option<Move>) -> Option<&Move> {
    m.as_ref().filter(|m| m.how == How::Carry)
}

// The part that a move takes over: another one, or the one of the same name.
fn taken<'a>(p: &'a Part, m: &'a Move) -> &'a str {
    match m.part.as_str() {
        "" => &p.id,
        other => other,
    }
}

// The parts of the drawing before that this one takes over.
pub fn takes(art: &Art) -> Vec<&str> {
    let all = art.all().into_iter();
    let all = all.filter_map(|p| Some(taken(p, carried(&p.come)?)));
    let mut out: Vec<&str> = all.filter(|id| film(id).is_none()).collect();
    out.sort_unstable();
    out.dedup();
    out
}

// In the first half of the way back into the window everything else leaves.
const GONE: f32 = 0.5;

// How long before the end of a drawing everything has left but what turns into the window again. None when nothing does.
pub fn goes_home(art: &Art) -> Option<f32> {
    let all = art.all().into_iter().filter_map(back);
    let gone = all.map(|m| m.at.secs + m.secs * (1.0 - GONE));
    gone.reduce(f32::max)
}

// The way of a part back into the window.
fn back(p: &Part) -> Option<&Move> {
    carried(&p.go).filter(|m| film(&m.part) == Some(Film::Screen))
}

// Whether something in a group turns into the window again and the group itself does not.
pub fn sends_home(p: &Part) -> bool {
    let sends = |q: &Part| back(q).is_some() || sends_home(q);
    p.kind == Kind::Group && back(p).is_none() && p.parts.iter().any(sends)
}

// When the last of them has arrived, in seconds. What follows one after the other counts as if all of it did.
fn arrives(art: &Art) -> f32 {
    let (mut last, mut late) = (0.0f32, 0.0);
    for p in art.all() {
        let copies = p.many.as_ref().map_or(1, |m| m.count(art.table(&m.data)));
        let after = copies.max(p.parts.len()).saturating_sub(1) as f32;
        late += p.come.as_ref().map_or(0.0, |m| m.each) * after;
        last = last.max(carried(&p.come).map_or(0.0, |m| m.at.secs + m.secs));
    }
    last + late
}

// The drawing before while something of it is on its way, and how far this one has taken its place.
pub fn gives_way<'a>(n: &Now<'a>) -> Option<(&'a Art, f32)> {
    let was = n.before?.look.art.as_deref()?;
    let over = arrives(n.art?).clamp(GROUND.0, GROUND.1);
    let k = smooth(n.c.run, 0.0, over);
    (k < 1.0).then_some((was, k))
}

// The old drawing at this moment, had it gone on.
fn going_on<'a>(n: &Now<'a>) -> Option<Now<'a>> {
    let near = n.before?;
    let end = Clock::new(near.len, near.len, near.len, (0.0, near.len));
    Some(Now {
        c: Clock {
            run: near.len + n.c.run,
            ..end
        },
        open: (true, true),
        stays: true,
        art: near.look.art.as_deref(),
        before: None,
        next: None,
        ..*n
    })
}

fn before<'a>(pen: &Pen, art: &Art, n: &Now<'a>, aside: f32) -> Option<Before<'a>> {
    let ids = takes(art);
    if ids.is_empty() || n.c.run + aside > arrives(art) + SPARE {
        return None;
    }
    let (now, stand) = (going_on(n)?, &n.before?.look.stand);
    let mut scout = pen.scout();
    (scout.at, scout.alpha) = (STILL, 1.0);
    scout.stand(stand);
    let at = scout.at;
    let was = fit(now.art?, &scout, &now);
    let kept = ids.clone();
    let only = Only::Where(ids, RefCell::default());
    let ties = Ties {
        kept,
        only: Some(&only),
        ..Ties::default()
    };
    on_page(&mut scout, &was, &now, aside, ties);
    let Only::Where(_, spots) = only else {
        return None;
    };
    Some(Before {
        now,
        at,
        aside,
        spots: spots.into_inner(),
    })
}

pub fn ties<'a>(pen: &Pen, art: &'a Art, n: &Now<'a>, aside: f32) -> Ties<'a> {
    Ties {
        kept: n.next.map_or(Vec::new(), takes),
        before: before(pen, art, n, aside),
        window: Some(Spot {
            on: of(&pen.page.on_window),
            frame: [0.0, 0.0, n.win[0], n.win[1]],
            round: n.corner,
            alpha: 1.0,
            tall: 0.0,
        }),
        home: goes_home(art).is_some(),
        only: None,
    }
}

// Whether a part can take any size, or only grows and shrinks as a whole.
pub fn stretches(p: &Part) -> bool {
    match p.kind {
        Kind::Box => p.dash.is_none(),
        Kind::Oval => p.dash.is_none() && p.part.is_none(),
        Kind::Picture => !model(p),
        Kind::Graphic | Kind::Chart | Kind::Stage => true,
        _ => false,
    }
}

impl<'a> Ties<'a> {
    // Whether that part of the old drawing can take any size.
    pub fn stretched(&self, id: &str) -> bool {
        let art = self.before.as_ref().and_then(|b| b.now.art);
        let old = art.and_then(|a| a.all().into_iter().find(|p| p.id == id));
        old.is_some_and(stretches)
    }

    // The way that a copy of a part is on now.
    pub fn trip(&self, p: &'a Part, l: &Live, moved: &Moved) -> Option<Trip<'a>> {
        // One that swings is past its end for a moment and not there yet.
        let (come, here, go) = (moved.p, moved.even >= 1.0, moved.leaves());
        let window = |m: &Move| film(&m.part) == Some(Film::Screen);
        let there = |far: f32| Trip {
            from: self.window.map(|s| (0, s)).into_iter().collect(),
            far,
            was: None,
        };
        let trip = match (carried(&p.come), carried(&p.go)) {
            (Some(m), _) if !here && window(m) => there(come),
            (Some(m), _) if !here => {
                let was = taken(p, m);
                let all = self.before.as_ref()?.spots.get(was)?;
                // Copies without one of their own share those there are, and what is left over goes to the first ones.
                let own = (l.i.min(all.len())..all.len()).step_by(l.n.max(1));
                let mut from: Vec<_> = own.map(|j| (j, all[j])).collect();
                if from.is_empty() {
                    let j = l.i % all.len().max(1);
                    from.push((j, *all.get(j)?));
                }
                Trip {
                    from,
                    far: come,
                    was: Some(was),
                }
            }
            (_, Some(m)) if go < 1.0 && window(m) => there(go),
            _ => return None,
        };
        (!trip.from.is_empty()).then_some(trip)
    }

    // Draws copies of a part of the old drawing where they are by now.
    pub fn old(&self, pen: &mut Pen, id: &str, copies: Vec<(usize, Spot)>) {
        let Some(b) = &self.before else { return };
        let Some(art) = b.now.art else { return };
        let only = Only::Draw(id, copies);
        pen.apart(|pen| {
            (pen.at, pen.alpha, pen.clip) = (b.at, 1.0, None);
            let ties = Ties {
                kept: vec![id],
                only: Some(&only),
                ..Ties::default()
            };
            on_page(pen, &fit(art, pen, &b.now), &b.now, b.aside, ties);
        });
    }
}

// How much of the new part and of the old one is there on the way. Two boxes change over without a hole between
// them; of anything else one goes while the other one comes.
pub fn change(both: bool, far: f32) -> [f32; 2] {
    match both {
        true => [1.0, 1.0 - smooth(far, 0.0, 0.6)],
        false => [smooth(far, 0.15, 0.7), 1.0 - smooth(far, 0.1, 0.6)],
    }
}

#[cfg(test)]
#[path = "carry_tests.rs"]
mod tests;
