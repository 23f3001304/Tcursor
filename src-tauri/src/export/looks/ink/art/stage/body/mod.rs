pub mod figure;
mod letters;
mod lines;

use super::super::draw::{outline, piece};
use super::super::live::Live;
use super::super::places::{frame, Places};
use crate::edit::art::num::Num;
use crate::edit::art::part::kinds::Kind;
use crate::edit::art::part::stage::Body;
use crate::edit::art::part::Part;
use crate::edit::art::ready::icons::filled;
use crate::export::looks::solid::shapes::{ball, capsule, card, cone, cube, ring, tube, turned};
use crate::export::looks::solid::{Mesh, Picture, Place, Skin};
use crate::shelf::Image;
use lines::{pulled, tubes};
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
        Kind::Picture => (side * 0.03).max(2.0),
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

// The bodies a part is made of, around the middle of its box with y up, where one unit of the stage is `k` long.
// `deep` is how thick flat things are here.
pub fn bodies(
    p: &Part,
    l: &Live,
    places: &Places,
    deep: Option<f32>,
    drawn: f32,
    k: f32,
) -> Bodies {
    let [x, y, w, h] = frame(p, l);
    let deep = l.or(&p.solid.deep, deep.unwrap_or(usual(p, l, [w, h]))) * k;
    let mid = [x + w / 2.0, y + h / 2.0];
    let [w, h] = [w * k, h * k];
    let round = p.round.as_ref().map(|r| l.num(r) * k);
    let one = |m: Arc<Mesh>| vec![(m, Place::STILL)];
    let draw = l.or(&p.draw, 1.0) * drawn;
    let fine = (w.max(h) / k * 0.0003).clamp(0.02, 0.3);
    let edges = || outline(p, l, places, fine);
    let part = l.or(&p.part, 1.0).clamp(0.0, 1.0);
    match p.kind {
        Kind::Box if !hollow(p) => {
            let least = w.min(h).min(deep);
            one(cube([w, h, deep], round.unwrap_or(least * 0.06)))
        }
        // A piece of a pie is a flat body, and so is the whole pie that it grows into.
        Kind::Oval if !hollow(p) && p.part.is_some() => {
            if part <= 0.0 {
                return Vec::new();
            }
            let edge = round.unwrap_or(deep * 0.08);
            pulled(&piece(frame(p, l), part, fine), mid, k, deep, edge)
        }
        Kind::Oval if !hollow(p) => vec![(ball(0.5), Place::sized([w, h, deep]))],
        Kind::Path if !hollow(p) => {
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
            tubes(&edges(), mid, k, thick, draw, closed, p.tips)
        }
        Kind::Icon => lines::part(p, l, [w, h], deep, draw),
        Kind::Words => letters::words(p, l, mid, k, deep, round),
        Kind::Picture => {
            let corner = round.unwrap_or(0.0);
            one(card(
                w,
                h,
                deep,
                corner,
                (deep * 0.3).min(corner.max(deep * 0.2)),
            ))
        }
        Kind::Solid => solid(p, l, [w, h, deep], round, k),
        _ => Vec::new(),
    }
}

fn solid(p: &Part, l: &Live, [w, h, deep]: [f32; 3], round: Option<f32>, k: f32) -> Bodies {
    let edge = round.unwrap_or(w.min(h) * 0.04);
    // Round ones are made as wide as they are deep, and then pressed into their box.
    let flat = Place::sized([1.0, 1.0, deep / w.max(1e-6)]);
    let thick = p.thick.as_ref().map(|t| l.num(t) * k);
    match p.solid.shape {
        Body::Cube => vec![(cube([w, h, deep], edge), Place::STILL)],
        Body::Ball => vec![(ball(0.5), Place::sized([w, h, deep]))],
        Body::Capsule => vec![(capsule(h, w / 2.0), flat)],
        Body::Tube => {
            let inner = thick.map_or(0.0, |t| (w / 2.0 - t).max(0.0));
            vec![(tube(h, w / 2.0, inner, edge), flat)]
        }
        Body::Cone => {
            let top = thick.map_or(0.0, |t| t / 2.0);
            vec![(cone(h, w / 2.0, top, edge), flat)]
        }
        // It stands up like a wheel, and `thick` is how thick its body is.
        Body::Ring => {
            let body = thick.unwrap_or(w * 0.2).min(w / 2.0);
            let ring = ring((w - body) / 2.0, body / 2.0);
            let up = Place::turned([90.0, 0.0, 0.0]);
            vec![(ring, Place::sized([1.0, h / w.max(1e-6), 1.0]).after(&up))]
        }
        Body::Turned => {
            let line: Vec<[f32; 2]> = {
                let on = |n: &Num| l.num(n) * k;
                p.points.iter().map(|q| q.each_ref().map(on)).collect()
            };
            let (lo, hi) = line.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| {
                (lo.min(p[1]), hi.max(p[1]))
            });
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
    skin.picture = Picture::new([w, h], data).map(Arc::new);
    skin.holes = image.data.iter().skip(3).step_by(4).any(|a| *a < 250);
    if p.solid.stuff.is_none() {
        skin.rough = 0.6;
        skin.glow = skin.glow.max(0.35);
    }
}
