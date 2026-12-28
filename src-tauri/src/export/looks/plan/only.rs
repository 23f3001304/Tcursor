use super::draft::Draft;
use super::numbers::{row, Role};
use super::told::{Moment, Told};
use super::window::shared::moves_window;
use super::{Draw, Out};
use crate::edit::art::part::film::Film;
use crate::edit::object::{Object, Of};
use crate::export::looks::core::films::CutOut;

// The shape of an object as a look asks for it. Looks that ask for the same one share it.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub object: String,
    pub of: Of,
    pub soft: f32,
    pub grow: f32,
    // Not the object but what is around it, this far.
    pub reach: f32,
}

// An object and the box that holds it at every moment, in shares of its picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Known {
    pub object: Object,
    pub around: [f32; 4],
}

// Why something is drawn for one object, or for everything but it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Why {
    Look,
    // Words and drawings. They stand in front of the picture and change nothing of it.
    Stands,
    // From one clip to the next. How far the object is on its way from how it was to how it is.
    Cut(f32),
    // The window moves for it. How far it has left its place: it throws a shadow then.
    Moves(f32),
}

// For whom a look is: the object with this shape in the plan's list, or everything but it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub nth: usize,
    // The first shape of the same object, whatever its edge is like.
    pub thing: usize,
    pub rest: bool,
    pub of: Of,
}

// Finds the shapes that the looks of a frame ask for. The webcam does not move with the window: somebody in it
// stands in front of a window that leaves, and a look that would move nobody else is not drawn at all.
pub fn shapes(told: &mut Vec<Told>, known: &[Known]) -> Vec<Shape> {
    let mut all: Vec<Shape> = Vec::new();
    told.retain_mut(|t| {
        let Some(only) = &t.live.look.only else {
            return true;
        };
        let known = known.iter().find(|k| k.object.id == only.object);
        let of = known.map_or(Of::Screen, |k| k.object.of);
        let moves = moves_window(t);
        if of == Of::Cam && moves {
            return only.rest;
        }
        let near = only.rest && only.reach > 0.0 && !moves;
        let shape = Shape {
            object: only.object.clone(),
            of,
            soft: only.soft,
            grow: only.grow,
            reach: if near { only.reach } else { 0.0 },
        };
        let there = all.iter().position(|s| *s == shape);
        let nth = there.unwrap_or(all.len());
        if there.is_none() {
            all.push(shape);
        }
        let same = |s: &Shape| s.object == only.object;
        t.only = Some(Part {
            nth,
            thing: all.iter().position(same).unwrap_or(nth),
            rest: only.rest && !near,
            of,
        });
        true
    });
    all
}

impl Moment<'_> {
    // What drawings can cut out: objects that are in the picture they are cut out of.
    pub(super) fn cut_out(&self, (film, object): (Film, String)) -> Option<CutOut> {
        let of = if film == Film::Cam {
            Of::Cam
        } else {
            Of::Screen
        };
        let mut known = self.known.iter();
        let known = known.find(|k| k.object.id == object && k.object.of == of)?;
        let [x, y, w, h] = known.around;
        let (s, src) = (self.screen, self.scene.src);
        let (kx, ky) = (s.0 as f32 / src.w.max(1.0), s.1 as f32 / src.h.max(1.0));
        let around = match of {
            Of::Cam => known.around,
            Of::Screen => [
                x * kx - src.x / src.w.max(1.0),
                y * ky - src.y / src.h.max(1.0),
                w * kx,
                h * ky,
            ],
        };
        Some(CutOut {
            film,
            object,
            around,
            from: 0,
            nth: 0,
        })
    }
}

// Finds the objects that drawings cut out of the pictures, and gives each a place behind those.
pub fn cut_outs(told: &mut [Told]) -> Vec<CutOut> {
    let mut all: Vec<CutOut> = Vec::new();
    for t in told {
        let (first, last) = (1 + t.stills[0], t.last);
        for c in &mut t.cuts {
            let same = |o: &&CutOut| o.film == c.film && o.object == c.object;
            if let Some(there) = all.iter().find(same) {
                (c.from, c.nth) = (there.from, there.nth);
                continue;
            }
            c.from = match c.film {
                Film::Screen => 0,
                Film::Cam => last,
                Film::Moment(ms) => first + t.moments.iter().position(|m| *m == ms).unwrap_or(0),
            };
            c.nth = last + 1 + all.len();
            all.push(c.clone());
        }
    }
    all
}

impl Draft {
    // Draws something for one object alone, or for everything but it.
    pub fn only(&mut self, part: Option<Part>, why: Why, draw: impl FnOnce(&mut Draft)) {
        let Some(p) = part else {
            return draw(self);
        };
        let all = self.all;
        let out = match why {
            Why::Look if p.rest => Out::OfPicture(p.nth),
            Why::Moves(_) if p.rest => Out::OfWindow(p.nth),
            _ => Out::Nothing,
        };
        self.bare(Draw::Aside { out }, &all, Role::default());
        self.panelled(p);
        let from = self.steps.len();
        draw(self);
        if self.steps.len() == from {
            self.steps.pop();
            return;
        }
        let (nth, rest) = (p.nth, p.rest);
        self.bare(Draw::Only { nth, rest, why }, &all, Role::default());
        let u = &mut self.steps.last_mut().expect("just added").u.0;
        let (turned, lifted) = match why {
            Why::Look | Why::Stands => (0.0, 0.0),
            Why::Cut(k) => (k, 0.0),
            Why::Moves(k) => (0.0, k),
        };
        u[row::KNOB] = [turned, if rest { 1.0 } else { 0.0 }, lifted, 0.0];
        if let Why::Moves(_) = why {
            self.away.push(p);
        }
        self.panelled(p);
    }

    // What the webcam's panel covers of the window is not there. And a hole is a little larger than its object, but
    // it ends where the window or the panel does, unless that has moved away from it or it has left that.
    fn panelled(&mut self, p: Part) {
        let whole = !self.away.iter().any(|a| a.rest || a.thing == p.thing);
        let Some(step) = self.steps.last_mut() else {
            return;
        };
        let u = &mut step.u.0;
        let ([x, y, w, h], round, alpha) = self.panel.unwrap_or_default();
        u[row::RECT] = [x, y, x + w, y + h];
        u[row::RECT2] = match p.of {
            Of::Screen => [round, alpha, if whole { 1.0 } else { 0.0 }, 0.0],
            Of::Cam => [round, 0.0, 2.0, 0.0],
        };
    }

    // The same for several looks one after the other: those for the same object are drawn as one.
    pub fn each(&mut self, looks: &[&Told], why: Why, draw: impl Fn(&mut Draft, &[&Told])) {
        for run in looks.chunk_by(|a, b| a.only == b.only) {
            self.only(run[0].only, why, |d| draw(d, run));
        }
    }
}

#[cfg(test)]
#[path = "only_tests.rs"]
mod tests;
