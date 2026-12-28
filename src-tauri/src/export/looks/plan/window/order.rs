use super::cast::{moves_for, Cast};
use super::shared::{share, Shared};
use crate::edit::art::part::film::Film;
use crate::edit::object::Of;
use crate::export::looks::catalog::Place;
use crate::export::looks::core::space::{mix, smooth};
use crate::export::looks::plan::draft::{Draft, Panel};
use crate::export::looks::plan::live::covers;
use crate::export::looks::plan::numbers::{row, Role};
use crate::export::looks::plan::only::Why;
use crate::export::looks::plan::told::Told;
use crate::export::looks::plan::Draw;
use crate::export::looks::story::gear::PLAIN;

// How far into a change-over an object that stays begins to turn into what it is after it.
const HOLDS: f32 = 0.6;

const ON_WINDOW: [Place; 4] = [Place::Depth, Place::Point, Place::Click, Place::Blur];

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
// comes or goes dissolves into the picture as it is without it, which is drawn first. `over`: that one is
// there already.
fn stand(d: &mut Draft, c: &Cast, held: &mut usize, n: usize, pen: bool, over: bool) {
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
    let without = !over && all.show < 1.0 && (!inner.is_empty() || c.with(&[]).posed);
    if without {
        stand(d, c, held, n - 1, false, false);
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
                pen: pen && !d.marked,
                ..Role::default()
            },
        );
    }
}

// The pointer on the plain picture, where the recording has it.
fn mark(d: &mut Draft, hand: f32) {
    let still = share(&[], [0.0; 2]);
    let (fx, dabs, many) = (PLAIN, "", 0);
    d.bare(Draw::Fx { fx, dabs, many }, &still, Role::default());
    let step = d.steps.last_mut().expect("just added");
    step.u.0[row::CUR][3] = hand;
    step.pen = true;
    d.marked = true;
}

// Puts the window where the looks want it: first for everybody, then for one object after the other. Every one
// of those is drawn over the picture without it and stays in the shape of its object.
fn stands<'a>(d: &mut Draft, c: &Cast<'a>, pen: bool) -> Cast<'a> {
    let mut now = c.among(|t| moves_for(t).is_none());
    let mut held = 0;
    stand(d, &now, &mut held, now.shapes.len(), pen, false);
    for p in c.parts() {
        let next = c.among(|t| {
            let there = moves_for(t).is_none_or(|o| o == p);
            there || now.has(t)
        });
        d.only(Some(p), Why::Moves(next.gone(p)), |d| {
            stand(d, &next, &mut held, next.shapes.len(), false, true)
        });
        if p.rest {
            now = next;
        }
    }
    for s in &mut d.steps {
        s.moves |= matches!(
            s.draw,
            Draw::Scene | Draw::Mesh { .. } | Draw::Join | Draw::Keep
        );
    }
    now
}

pub fn draw(d: &mut Draft, c: &Cast, before: bool, panel: Option<Panel>) {
    let split = !c.parts().is_empty();
    let all = c.among(|t| moves_for(t).is_none());
    let n = all.shapes.len();
    let own = all.takes().last().map_or(1.0, |v| v * c.alpha);
    // INVARIANT: the pointer is painted once. A single shape does it itself. When the window's picture
    // is needed more than once, the pointer is painted on that picture and nowhere else.
    // A drawing that shows the window shows the pointer on it too.
    let films = |t: &&Told| t.shows.contains(&Film::Screen);
    let filmed = c.alpha >= 0.001 && c.rest.iter().any(films);
    let posed = all.with(&[]).posed;
    let on_picture =
        split || n > 1 || (n == 1 && own < 1.0 && posed) || (filmed && (n == 1 || posed));
    if on_picture || filmed {
        let all = d.all;
        let role = Role {
            pen: true,
            ..Role::default()
        };
        d.bare(Draw::Hand, &all, role);
    }
    if split {
        mark(d, d.all.hand);
    }
    let now = stands(d, c, !on_picture);
    let from = d.steps.len();
    // Somebody in the webcam is only there once the webcam is.
    let late = |t: &&Told| t.only.is_some_and(|p| p.of == Of::Cam);
    let lies = ON_WINDOW.iter().flat_map(|&p| c.of_place(p));
    let (late, lies): (Vec<_>, Vec<_>) = lies.partition(late);
    // A written effect does with the pointer what it does with everything else, so it has to be there first.
    // The same goes for a flat ground, which covers it, for a drawing, which lies on the whole picture, and for
    // a look that is not for everything.
    let written = |t: &&Told| {
        let look = t.live.look;
        look.made.is_some() || look.art.is_some() || covers(look) || t.only.is_some()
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
    d.each(&lies, Why::Look, |d, some| d.on_window(some));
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
        let far = t.live.run / t.live.len.max(0.001);
        d.only(t.only, Why::Cut(smooth(far, HOLDS, 1.0)), |d| {
            d.mesh(t, &all, free);
            d.fx(t, &all, Role::default());
        });
    }
    if now.shapes.is_empty() {
        for t in c.lights(true) {
            d.fx(t, &all, Role::default());
        }
    }
    if panel.is_some() {
        d.bare(Draw::Camera, &all, Role::default());
        d.panel = panel;
    }
    d.each(&late, Why::Look, |d, some| d.on_window(some));
    d.each(&c.lights(false), Why::Look, |d, some| {
        some.iter().for_each(|t| d.fx(t, &all, Role::default()))
    });
    d.each(&c.of_place(Place::Words), Why::Stands, |d, some| {
        d.words(some)
    });
}

#[cfg(test)]
#[path = "order_tests.rs"]
mod tests;
