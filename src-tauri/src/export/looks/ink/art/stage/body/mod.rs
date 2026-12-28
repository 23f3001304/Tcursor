pub mod figure;
mod letters;
pub mod lines;

use super::super::draw::{outline, piece};
use super::super::live::Live;
use super::super::places::{frame, Places};
use crate::edit::art::num::Num;
use crate::edit::art::part::kinds::Kind;
use crate::edit::art::part::spot::Spot;
use crate::edit::art::part::stage::Body;
use crate::edit::art::part::Part;
use crate::edit::art::ready::icons::filled;
use crate::export::looks::core::space::within as between;
use crate::export::looks::solid::shapes::{
    ball, bent, capsule, card, cone, cube, ring, tube, turned, walled,
};
use crate::export::looks::solid::{Mesh, Picture, Place, Skin};
use crate::shelf::Image;
use lines::{lines, pulled, tubes};
use std::sync::Arc;

pub type Bodies = Vec<(Arc<Mesh>, Place)>;

// How thick a line in the room is when nothing is said.
const THICK: f32 = 14.0;

// How deep a part is when nothing is said, in its own units.
fn usual(p: &Part, l: &Live, [w, h]: [f32; 2]) -> f32 {
    let side = w.min(h);
    match p.kind {
        Kind::Oval if p.part.is_some() => side * 0.2,
        Kind::Box | Kind::Oval | Kind::Solid => side,
        Kind::Words => super::super::places::size(p, l) * 0.22,
        Kind::Picture | Kind::Graphic => (side * 0.03).max(2.0),
        _ => side * 0.2,
    }
}

// A part of which only the line is there: a tube that can be drawn bit by bit.
pub fn hollow(p: &Part) -> bool {
    match p.kind {
        Kind::Icon => !filled(&p.icon),
        Kind::Box | Kind::Oval | Kind::Path => p.fill.is_none() && !p.line.is_empty(),
        _ => false,
    }
}

// How deep a part is, where flat things are `flat` thick.
pub fn thick(p: &Part, l: &Live, flat: Option<f32>, size: [f32; 2]) -> f32 {
    l.or(&p.solid.deep, flat.unwrap_or(usual(p, l, size)))
}

// What the bodies of a part have to know: how deep it is, how much of its lines is there, how long one unit of the
// stage is, and how thick its wall is where it is hollow.
#[derive(Clone, Copy)]
pub struct Ask {
    pub deep: f32,
    pub drawn: f32,
    pub k: f32,
    pub shell: Option<f32>,
}

// The bodies a part is made of, around the middle of its box with y up.
pub fn bodies(p: &Part, l: &Live, places: &Places, ask: Ask) -> Bodies {
    let k = ask.k;
    let [x, y, w, h] = frame(p, l);
    let deep = ask.deep * k;
    let mid = [x + w / 2.0, y + h / 2.0];
    let [w, h] = [w * k, h * k];
    let round = p.round.as_ref().map(|r| l.num(r) * k);
    let one = |m: Arc<Mesh>| vec![(m, Place::STILL)];
    let draw = l.or(&p.draw, 1.0) * ask.drawn;
    let fine = (w.max(h) / k * 0.0003).clamp(0.02, 0.3);
    let edges = || outline(p, l, places, fine);
    let part = l.or(&p.part, 1.0).clamp(0.0, 1.0);
    // A body with a smaller one of the same shape left out of it.
    let with_wall = |make: &dyn Fn(f32) -> Bodies| {
        let wall = ask.shell.map_or(0.0, |s| s * k);
        let all = make(0.0);
        if wall <= 0.0 || wall * 2.0 >= w.min(h).min(deep) {
            return all;
        }
        let pairs = all.iter().zip(make(wall));
        let hollow = |((o, on), (i, at)): (&(Arc<Mesh>, Place), (Arc<Mesh>, Place))| {
            (walled(o, &i, on.undone().after(&at)), *on)
        };
        pairs.map(hollow).collect()
    };
    match p.kind {
        Kind::Box if !hollow(p) => {
            let edge = round.unwrap_or(w.min(h).min(deep) * 0.06);
            with_wall(&|s| {
                let size = [w, h, deep].map(|v| v - 2.0 * s);
                one(cube(size, (edge - s).max(0.0)))
            })
        }
        // A piece of a pie is a flat body, and so is the whole pie that it grows into.
        Kind::Oval if !hollow(p) && p.part.is_some() => {
            if part <= 0.0 {
                return Vec::new();
            }
            let edge = round.unwrap_or(deep * 0.08);
            pulled(&piece(frame(p, l), part, fine), mid, k, deep, edge)
        }
        Kind::Oval if !hollow(p) => with_wall(&|s| {
            let size = [w, h, deep].map(|v| v - 2.0 * s);
            vec![(ball(0.5), Place::sized(size))]
        }),
        Kind::Path | Kind::Line if !hollow(p) && (p.kind == Kind::Path || p.band()) => {
            let edge = round.unwrap_or(deep * 0.12);
            pulled(&edges(), mid, k, deep, edge)
        }
        Kind::Line | Kind::Path | Kind::Box | Kind::Oval => {
            let thick = l.or(&p.thick, THICK) * k;
            let closed = p.kind != Kind::Line;
            let draw = if p.kind == Kind::Oval {
                draw * part
            } else {
                draw
            };
            let lines = lines(p, l, places, fine);
            tubes(&lines, mid, k, thick, draw, closed, p.tips)
        }
        Kind::Icon => lines::part(p, l, [w, h], deep, draw),
        Kind::Words => letters::words(p, l, mid, k, deep, round),
        Kind::Picture => {
            let corner = round.unwrap_or(0.0);
            let curl = l.or(&p.solid.curl, 0.0);
            if curl.abs() > 0.5 {
                return one(bent([w, h, deep], corner, curl));
            }
            one(card(
                w,
                h,
                deep,
                corner,
                (deep * 0.3).min(corner.max(deep * 0.2)),
            ))
        }
        Kind::Solid => with_wall(&|s| solid(p, l, [w, h, deep], round, k, s)),
        _ => Vec::new(),
    }
}

// A body that stands upright, or what lies `wall` below its surface.
fn solid(p: &Part, l: &Live, size: [f32; 3], round: Option<f32>, k: f32, wall: f32) -> Bodies {
    let edge = (round.unwrap_or(size[0].min(size[1]) * 0.04) - wall).max(0.0);
    let thick = p.thick.as_ref().map(|t| l.num(t) * k);
    let [w, h, deep] = size.map(|v| v - 2.0 * wall);
    // Round ones are made as wide as they are deep, and then pressed into their box.
    let flat = Place::sized([1.0, 1.0, deep / w.max(1e-6)]);
    match p.solid.shape {
        Body::Cube => vec![(cube([w, h, deep], edge), Place::STILL)],
        Body::Ball => vec![(ball(0.5), Place::sized([w, h, deep]))],
        Body::Capsule => vec![(capsule(h, w / 2.0), flat)],
        Body::Tube => {
            let inner = thick.map_or(0.0, |t| (size[0] / 2.0 - t).max(0.0));
            let inner = if inner > 0.0 { inner + wall } else { 0.0 };
            vec![(tube(h, w / 2.0, inner, edge), flat)]
        }
        Body::Cone => {
            let top = thick.map_or(0.0, |t| (t / 2.0 - wall).max(0.0));
            vec![(cone(h, w / 2.0, top, edge), flat)]
        }
        // It stands up like a wheel, and `thick` is how thick its body is.
        Body::Ring => {
            let [w, h, _] = size;
            let body = thick.unwrap_or(w * 0.2).min(w / 2.0);
            let ring = ring((w - body) / 2.0, (body / 2.0 - wall).max(1e-4));
            let up = Place::turned([90.0, 0.0, 0.0]);
            vec![(ring, Place::sized([1.0, h / w.max(1e-6), 1.0]).after(&up))]
        }
        Body::Turned => {
            let line = || {
                let on = |n: &Num| l.num(n) * k;
                p.points.iter().map(move |Spot([r, y, _])| [on(r), on(y)])
            };
            let (lo, hi) = line().fold((f32::MAX, f32::MIN), |(lo, hi), p| {
                (lo.min(p[1]), hi.max(p[1]))
            });
            let within = |[r, y]: [f32; 2]| [(r - wall).max(0.0), between(y, lo + wall, hi - wall)];
            let line: Vec<[f32; 2]> = line().map(within).collect();
            match line.len() {
                0 | 1 => Vec::new(),
                _ => vec![(turned(&line, true), Place::at([0.0, -(lo + hi) / 2.0, 0.0]))],
            }
        }
    }
}

// A picture on a card shows its own colours in any light, only a little shaded.
pub fn dressed(skin: &mut Skin, p: &Part, image: &Image) {
    let [w, h] = image.size.map(|v| v as u32);
    // The renderer takes colours that do not hold the opacity.
    let plain = |c: &[u8]| {
        let a = c[3].max(1) as u32;
        let own = |v: u8| ((v as u32 * 255 + a / 2) / a).min(255) as u8;
        [own(c[0]), own(c[1]), own(c[2]), c[3]]
    };
    let data = image.data.chunks_exact(4).flat_map(plain).collect();
    skin.picture = Picture::new([w, h], data).map(|p| Arc::new(p.alone()));
    skin.holes = image.data.iter().skip(3).step_by(4).any(|a| *a < 250);
    if p.solid.stuff.is_none() {
        skin.rough = 0.6;
        skin.glow = skin.glow.max(0.35);
    }
}
