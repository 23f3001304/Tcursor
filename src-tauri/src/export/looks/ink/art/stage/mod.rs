mod body;
mod cast;
mod name;
mod skin;

use super::live::Live;
use super::part::due::Over;
use super::places::{frame, Frame, Places};
use crate::edit::art::part::kinds::Kind;
use crate::edit::art::part::stage::{Eye as Said, Solid};
use crate::edit::art::part::Part;
use crate::export::looks::ink::letters::fonts::pictured::SHARP;
use crate::export::looks::ink::pen::Pen;
use crate::export::looks::solid::{self, Eye, Ground, Lamp, Place, Scene};
use crate::shelf::{self, Image};
use cast::Cast;

// How far things and their shadows may reach out of the box of a stage, in parts of its shorter side, and out of
// their own box when they stand alone, in parts of its longer side.
const ROOM: f32 = 0.14;
const ALONE: f32 = 0.34;
// The most pixels of one picture. More of them take too long to be drawn for every frame.
const MOST: f32 = 2.4e6;

pub fn model(p: &Part) -> bool {
    p.kind == Kind::Picture && shelf::asset(&p.asset).is_some_and(|a| a.kind == shelf::Kind::Model)
}

// A body that lies on a sheet and not in a stage.
pub fn alone(p: &Part) -> bool {
    p.kind == Kind::Solid || model(p)
}

struct View {
    // The box that is looked at, and what lies around it.
    on: Frame,
    room: f32,
    // The corner from which the places of the things count.
    corner: [f32; 2],
    eye: Eye,
}

impl View {
    fn whole(&self) -> Frame {
        let ([x, y, w, h], m) = (self.on, self.room);
        [x - m, y - m, w + 2.0 * m, h + 2.0 * m]
    }

    // From the units of the sheet, with y up, to those of the scene.
    fn root(&self) -> Place {
        let ([x, y, w, h], [.., rw, rh]) = (self.on, self.whole());
        let k = 1.0 / rw.min(rh).max(1.0);
        let mid = [
            self.corner[0] - x - w / 2.0,
            y + h / 2.0 - self.corner[1],
            0.0,
        ];
        Place::sized([k; 3]).after(&Place::at(mid))
    }
}

fn eye(said: Option<&Said>, l: &Live, usual: Eye, mid: [f32; 2], root: &Place) -> Eye {
    let Some(e) = said else { return usual };
    let [x, y, z] = [l.or(&e.x, mid[0]), l.or(&e.y, mid[1]), l.or(&e.z, 0.0)];
    Eye {
        turn: l.or(&e.turn, usual.turn),
        tip: l.or(&e.tip, usual.tip),
        roll: l.or(&e.roll, usual.roll),
        zoom: l.or(&e.zoom, usual.zoom),
        near: l.or(&e.near, usual.near),
        at: root.put([x, -y, z]),
    }
}

fn lamp(s: &Solid, l: &Live) -> Lamp {
    let usual = Lamp::default();
    let Some(a) = &s.lamp else { return usual };
    Lamp {
        turn: l.or(&a.turn, usual.turn),
        up: l.or(&a.up, usual.up),
        strength: l.or(&a.strength, usual.strength),
        warm: l.or(&a.warm, usual.warm),
        soft: l.or(&a.soft, usual.soft),
        rim: l.or(&a.rim, usual.rim),
        shade: l.or(&a.shade, usual.shade),
        ..usual
    }
}

fn floor(s: &Solid, l: &Live, root: &Place, cast: &Cast) -> Option<Ground> {
    let f = s.floor.as_ref()?;
    let high = match &f.y {
        Some(y) => root.put([0.0, -l.num(y), 0.0])[1],
        None => cast.lowest()?,
    };
    let usual = Ground::default();
    Some(Ground {
        high,
        alpha: l.or(&f.alpha, usual.alpha),
        ..usual
    })
}

// How many pixels the picture gets: as many as it takes on the page, so that none of them is drawn twice.
// A page that is drawn twice for one frame shows the same picture both times.
fn pixels(pen: &mut Pen, [_, _, w, h]: Frame) -> [usize; 2] {
    let k = pen.grows() * pen.page.k;
    let (w, h) = (w * k, h * k);
    let most = (SHARP / w.max(h)).min((MOST / (w * h).max(1.0)).sqrt());
    let k = most.min(1.0);
    let own = [w, h].map(|v| (v * k).round().max(1.0) as usize);
    *pen.sizes.entry(pen.mark).or_insert(own)
}

fn shown(pen: &mut Pen, cast: Cast, s: &Solid, l: &Live, v: &View, root: &Place, alpha: f32) {
    if cast.things.is_empty() || alpha <= 0.002 {
        return;
    }
    let (on, ground) = (v.whole(), floor(s, l, root, &cast));
    let [w, h] = pixels(pen, on);
    if w < 2 || h < 2 {
        return;
    }
    let scene = Scene {
        eye: v.eye,
        lamp: lamp(s, l),
        ground,
        things: cast.things,
    };
    let name = name::of(&scene, cast.seen, [w, h]);
    let image = name::kept(name, || Image {
        size: [w, h],
        data: solid::picture(&scene, w, h),
    });
    pen.sharp(&format!("stage/{name:016x}"), image, on, alpha);
}

// A stage in its box. Its parts count from its corner.
pub fn stage<'a>(
    pen: &mut Pen,
    p: &'a Part,
    l: &Live<'a>,
    at: Frame,
    inner: Over<'a>,
    places: &Places<'a>,
) {
    let l = &l.still();
    let [x, y, w, h] = at;
    if w < 1.0 || h < 1.0 {
        return;
    }
    let mut v = View {
        on: at,
        room: if p.clip { 0.0 } else { ROOM * w.min(h) },
        corner: [x, y],
        eye: Eye::default(),
    };
    let root = v.root();
    v.eye = eye(
        p.solid.eye.as_ref(),
        l,
        Eye::default(),
        [w / 2.0, h / 2.0],
        &root,
    );
    let mut cast = Cast::default();
    cast.all(places, &p.parts, l, inner, &root, 1.0);
    shown(pen, cast, &p.solid, l, &v, &root, 1.0);
}

// A body without a stage, seen a little from the side and from above.
pub fn single<'a>(pen: &mut Pen, p: &'a Part, l: &Live<'a>, over: Over<'a>, places: &Places<'a>) {
    let at = frame(p, l);
    let l = &l.still();
    let [x, y, w, h] = at;
    if w < 1.0 || h < 1.0 {
        return;
    }
    let mut v = View {
        on: at,
        room: ALONE * w.max(h),
        corner: [0.0; 2],
        eye: Eye::default(),
    };
    let root = v.root();
    let usual = match p.kind {
        Kind::Solid => Eye {
            turn: -24.0,
            tip: 16.0,
            ..Eye::default()
        },
        _ => Eye {
            tip: 8.0,
            ..Eye::default()
        },
    };
    v.eye = eye(
        p.solid.eye.as_ref(),
        l,
        usual,
        [x + w / 2.0, y + h / 2.0],
        &root,
    );
    let mut cast = Cast::default();
    let alpha = cast.alone(places, p, l, over, &root);
    shown(pen, cast, &p.solid, l, &v, &root, alpha);
}

#[cfg(test)]
#[path = "stage_tests.rs"]
mod tests;
