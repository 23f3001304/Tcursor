use super::shared::{moves_window, share, Shared};
use crate::export::looks::catalog::Place;
use crate::export::looks::core::space::P2;
use crate::export::looks::plan::only::Part;
use crate::export::looks::plan::told::Told;

// For whom a look moves the window, when it does not move all of it.
pub fn moves_for(t: &Told) -> Option<Part> {
    t.only.filter(|_| moves_window(t))
}

// What is on in this frame, sorted by what it is drawn on.
pub struct Cast<'a> {
    // Window shapes, from the innermost to the one that holds all the others.
    pub shapes: Vec<&'a Told<'a>>,
    // Everything else.
    pub rest: Vec<&'a Told<'a>>,
    pub mid: P2,
    // How much of the window there is at all.
    pub alpha: f32,
}

// How much each shape still says about where the window is: the outer one all, the others only for as
// long as the ones around them come or go.
pub fn weights(takes: &[f32]) -> Vec<f32> {
    let left = |i: usize| takes[i + 1..].iter().map(|own| 1.0 - own).product();
    (0..takes.len()).map(left).collect()
}

impl<'a> Cast<'a> {
    // The clicks play on the window, so what they do to it happens inside every shape in space.
    pub fn of(told: &'a [Told<'a>], mid: P2, alpha: f32) -> Cast<'a> {
        let (mut shapes, rest): (Vec<_>, Vec<_>) = told.iter().partition(|t| t.is_shape());
        // A shape for one object is the outermost: what everybody sees stands inside it.
        let whose = |t: &Told| moves_for(t).map(|p| (!p.rest, p.nth));
        shapes.sort_by_key(|t| (whose(t), t.place() != Place::Click));
        Cast {
            shapes,
            rest,
            mid,
            alpha,
        }
    }

    pub fn among(&self, keep: impl Fn(&Told) -> bool) -> Cast<'a> {
        let some = |all: &[&'a Told<'a>]| all.iter().copied().filter(|t| keep(t)).collect();
        Cast {
            shapes: some(&self.shapes),
            rest: some(&self.rest),
            ..*self
        }
    }

    // How far the window has gone from its place for the looks of one part.
    pub fn gone(&self, p: Part) -> f32 {
        let own = self.shapes.iter().chain(&self.rest);
        let own = own.filter(|t| moves_for(t) == Some(p));
        own.map(|t| t.show() * t.state.p.clamp(0.0, 1.0))
            .fold(0.0, f32::max)
    }

    // Without the looks that move one object alone: the window does not follow those.
    pub fn settled(&self) -> Cast<'a> {
        self.among(|t| moves_for(t).is_none_or(|p| p.rest))
    }

    // For whom the window is moved apart from the rest. First come those that leave an object where it is.
    pub fn parts(&self) -> Vec<Part> {
        let every = self.shapes.iter().chain(&self.rest);
        let mut all: Vec<Part> = every.filter_map(|t| moves_for(t)).collect();
        all.sort_by_key(|p| (!p.rest, p.nth));
        all.dedup();
        all
    }

    // How far each shape has taken over from what was there before it: from the shapes inside it, or
    // from a window that only stands somewhere else.
    pub fn takes(&self) -> Vec<f32> {
        let moved = self.rest.iter().filter(|t| moves_window(t));
        let mut over = moved.map(|t| t.show()).fold(0.0, f32::max);
        let own = self.shapes.iter().map(|t| {
            let own = t.takes(over);
            over = over.max(t.show());
            own
        });
        own.collect()
    }

    pub fn has(&self, t: &Told) -> bool {
        let same = |o: &&Told| std::ptr::eq(*o, t);
        self.shapes.iter().chain(&self.rest).any(same)
    }

    pub fn of_place(&self, place: Place) -> Vec<&'a Told<'a>> {
        let of = self.rest.iter().filter(|t| t.place() == place);
        of.copied().collect()
    }

    pub fn lights(&self, behind: bool) -> Vec<&'a Told<'a>> {
        let mut all = self.of_place(Place::Light);
        all.retain(|t| t.live.gear.behind == behind);
        all
    }

    pub fn with(&self, shapes: &[(&Told, f32)]) -> Shared {
        let rest = self.rest.iter().map(|t| (*t, 1.0));
        share(
            &rest.chain(shapes.iter().copied()).collect::<Vec<_>>(),
            self.mid,
        )
    }

    // What all looks together say about the window in the finished picture.
    pub fn shared(&self) -> Shared {
        let k = weights(&self.takes());
        self.with(&self.shapes.iter().copied().zip(k).collect::<Vec<_>>())
    }
}
