mod body;
mod cast;
mod seen;

use super::live::Live;
use super::part::due::Over;
use super::places::{frame, Frame, Places};
use crate::edit::art::part::kinds::Kind;
use crate::edit::art::part::Part;
use crate::export::looks::ink::pen::Pen;
use crate::export::looks::solid::{self, Eye, Scene};
use crate::shelf::{self, Image};
use cast::Cast;
use seen::around::{note, pixels, Around};
use seen::eye::Room;
use seen::{name, scene};

pub use seen::around::free;
pub use seen::pin::Held;

// How far things and their shadows may reach out of the box of a stage, in parts of its shorter side, and out of
// their own box when they stand alone, in parts of its longer side.
const ROOM: f32 = 0.14;
const ALONE: f32 = 0.34;

pub fn model(p: &Part) -> bool {
    p.kind == Kind::Picture && shelf::asset(&p.asset).is_some_and(|a| a.kind == shelf::Kind::Model)
}

// A body that lies on a sheet and not in a stage.
pub fn alone(p: &Part) -> bool {
    p.kind == Kind::Solid || model(p)
}

// What is drawn as a picture of a room, which is slow.
pub fn solid(p: &Part) -> bool {
    p.kind == Kind::Stage || alone(p)
}

fn shown(pen: &mut Pen, scene: &Scene, seen: u64, on: Frame, alpha: f32) {
    if scene.things.is_empty() || alpha <= 0.002 {
        return;
    }
    let Some((window, [w, h], on)) = pixels(pen, on).filter(|(_, [w, h], _)| *w > 1 && *h > 1)
    else {
        return;
    };
    let name = name::of(scene, seen, [w, h], &window);
    let image = name::kept(name, || Image {
        size: [w, h],
        data: solid::part(scene, w, h, window),
    });
    pen.sharp(&format!("stage/{name:016x}"), image, on, alpha);
}

// A stage in its box. Its parts count from its corner. Gives what is in it, for what holds on to that.
pub fn stage<'a>(
    pen: &mut Pen,
    p: &'a Part,
    l: &Live<'a>,
    at: Frame,
    inner: Over<'a>,
    places: &Places<'a>,
) -> Option<Held> {
    let l = &l.still();
    let [x, y, w, h] = at;
    if w < 1.0 || h < 1.0 {
        return None;
    }
    let around = Around {
        on: at,
        room: if p.clip { 0.0 } else { ROOM * w.min(h) },
        corner: [x, y],
    };
    if pen.scouts {
        note(pen, around.whole());
        return None;
    }
    let root = around.root();
    let room = Room {
        root: &root,
        mid: [w / 2.0, h / 2.0],
        size: free(pen, l, at),
        usual: Eye::default(),
    };
    let (scene, mut cast) = scene(&p.solid, l, &room, |l| {
        let mut cast = Cast::default();
        cast.stage(places, p, l, inner, &root, at);
        cast
    });
    shown(pen, &scene, cast.seen, around.whole(), 1.0);
    cast.things = scene.things;
    Some(Held {
        cast,
        eye: scene.eye,
        on: around.whole(),
        at: pen.at,
        root,
        rooms: Default::default(),
    })
}

// A body without a stage, seen a little from the side and from above.
pub fn single<'a>(pen: &mut Pen, p: &'a Part, l: &Live<'a>, over: Over<'a>, places: &Places<'a>) {
    let at = frame(p, l);
    let l = &l.still();
    let [x, y, w, h] = at;
    if w < 1.0 || h < 1.0 {
        return;
    }
    let around = Around {
        on: at,
        room: ALONE * w.max(h),
        corner: [0.0; 2],
    };
    if pen.scouts {
        return note(pen, around.whole());
    }
    let root = around.root();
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
    let room = Room {
        root: &root,
        mid: [x + w / 2.0, y + h / 2.0],
        size: [w, h],
        usual,
    };
    let mut alpha = 0.0;
    let (scene, cast) = scene(&p.solid, l, &room, |l| {
        let mut cast = Cast::default();
        alpha = cast.alone(places, p, l, over, &root);
        cast
    });
    shown(pen, &scene, cast.seen, around.whole(), alpha);
}

#[cfg(test)]
#[path = "stage_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "space_tests.rs"]
mod space_tests;
