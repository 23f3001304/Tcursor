use super::shared::{moves_window, share, Shared};
use crate::edit::art::part::film::Film;
use crate::export::looks::catalog::Place;
use crate::export::looks::core::space::{mix, P2};
use crate::export::looks::plan::draft::Draft;
use crate::export::looks::plan::live::covers;
use crate::export::looks::plan::numbers::Role;
use crate::export::looks::plan::told::Told;
use crate::export::looks::plan::Draw;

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

const ON_WINDOW: [Place; 4] = [Place::Depth, Place::Point, Place::Click, Place::Blur];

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
        shapes.sort_by_key(|t| t.place() != Place::Click);
        Cast {
            shapes,
            rest,
            mid,
            alpha,
        }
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

    fn of_place(&self, place: Place) -> Vec<&'a Told<'a>> {
        let of = self.rest.iter().filter(|t| t.place() == place);
        of.copied().collect()
    }

    fn lights(&self, behind: bool) -> Vec<&'a Told<'a>> {
        let mut all = self.of_place(Place::Light);
        all.retain(|t| t.live.gear.behind == behind);
        all
    }

    fn with(&self, shapes: &[(&Told, f32)]) -> Shared {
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

// Draws the shapes `..n` into the window's own picture, one into the other, so the next one holds them.
fn hold(d: &mut Draft, c: &Cast, held: &mut usize, n: usize) {
    let role = Role {
        inner: true,
        ..Role::default()
    };
    for t in c.shapes.iter().take(n).skip(*held) {
        let mut own = share(&[(t, 1.0)], c.mid);
        own.show = t.show();
        own.pose.grow *= mix(1.0, t.live.gear.fit, (t.state.p * 1.6).clamp(0.0, 1.0));
        d.bare(Draw::Scene, &own, Role { bare: true, ..role });
        d.mesh(
            t,
            &own,
            Role {
                inside: true,
                ..role
            },
        );
        d.bare(Draw::Keep, &own, role);
    }
    *held = n.max(*held);
}

// The window in space: the first `n` shapes, or only its new place when there is none. A shape that
// comes or goes dissolves into the picture as it is without it, which is drawn first.
fn stand(d: &mut Draft, c: &Cast, held: &mut usize, n: usize, pen: bool) {
    let Some((outer, inner)) = c.shapes[..n].split_last() else {
        let mut all = c.with(&[]);
        if all.posed {
            all.show *= c.alpha;
            d.bare(Draw::Scene, &all, Role::default());
            join(d, &all, !c.shapes.is_empty());
        }
        return;
    };
    let own = c.takes()[n - 1];
    let mut all = c.with(&[(outer, 1.0)]);
    all.show = own * c.alpha;
    let without = all.show < 1.0 && (!inner.is_empty() || c.with(&[]).posed);
    if without {
        stand(d, c, held, n - 1, false);
    }
    hold(d, c, held, n - 1);
    let bare = Role {
        bare: true,
        ..Role::default()
    };
    d.bare(Draw::Scene, &all, bare);
    for t in c.lights(true) {
        d.fx(t, &all, bare);
    }
    let role = Role {
        inside: true,
        pen,
        ..Role::default()
    };
    d.mesh(outer, &all, role);
    d.fx(outer, &all, Role::default());
    join(d, &all, !without);
}

// `pen`: the picture below is the plain one, which leaves the pointer to the passes.
fn join(d: &mut Draft, all: &Shared, pen: bool) {
    if all.show < 1.0 {
        d.bare(
            Draw::Join,
            all,
            Role {
                pen,
                ..Role::default()
            },
        );
    }
}

pub fn draw(d: &mut Draft, c: &Cast, before: bool, webcam: bool) {
    let n = c.shapes.len();
    let own = c.takes().last().map_or(1.0, |v| v * c.alpha);
    // INVARIANT: the pointer is painted once. A single shape does it itself. When the window's picture
    // is needed more than once, the pointer is painted on that picture and nowhere else.
    // A drawing that shows the window shows the pointer on it too.
    let films = |t: &&Told| t.shows.contains(&Film::Screen);
    let filmed = c.alpha >= 0.001 && c.rest.iter().any(films);
    let posed = c.with(&[]).posed;
    let on_picture = n > 1 || (n == 1 && own < 1.0 && posed) || (filmed && (n == 1 || posed));
    if on_picture || filmed {
        let all = d.all;
        let role = Role {
            pen: true,
            ..Role::default()
        };
        d.bare(Draw::Hand, &all, role);
    }
    stand(d, c, &mut 0, n, !on_picture);
    let from = d.steps.len();
    let lies: Vec<_> = ON_WINDOW.iter().flat_map(|&p| c.of_place(p)).collect();
    // A written effect does with the pointer what it does with everything else, so it has to be there first.
    // The same goes for a flat ground, which covers it, and for a drawing: it lies on the whole picture.
    let written = |t: &&Told| {
        let look = t.live.look;
        look.made.is_some() || look.art.is_some() || covers(look)
    };
    let free = c.alpha >= 0.001 && n == 0 && !on_picture;
    let first = free
        && (lies
            .iter()
            .chain(&c.of_place(Place::Words))
            .any(|t| written(t))
            || c.lights(false).iter().any(|t| written(t)));
    if first {
        d.hand(from);
    }
    d.on_window(&lies);
    let cut = c.of_place(Place::Cut);
    let moved = before || !cut.is_empty() || d.all.posed || d.steps.len() > from;
    if free && moved && !first {
        d.hand(from);
    }
    if before {
        return;
    }
    let all = d.all;
    let free = Role {
        free: true,
        ..Role::default()
    };
    for t in cut {
        d.mesh(t, &all, free);
        d.fx(t, &all, Role::default());
    }
    if n == 0 {
        for t in c.lights(true) {
            d.fx(t, &all, Role::default());
        }
    }
    if webcam {
        d.bare(Draw::Camera, &all, Role::default());
    }
    for t in c.lights(false) {
        d.fx(t, &all, Role::default());
    }
    d.words(&c.of_place(Place::Words));
}

#[cfg(test)]
#[path = "order_tests.rs"]
mod tests;
