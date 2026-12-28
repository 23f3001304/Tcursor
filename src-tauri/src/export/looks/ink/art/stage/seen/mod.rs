pub mod around;
pub mod eye;
pub mod name;
pub mod pin;

use super::super::live::Live;
use super::cast::Cast;
use crate::edit::art::part::stage::Solid;
use crate::export::looks::solid::{Ground, Lamp, Place, Scene, Thing};
use eye::{eye, focus, Room};
use std::collections::HashMap;

// How long a stage is open for each picture at the most, in seconds.
const FRAME: f32 = 1.0 / 30.0;

fn lamp(s: &Solid, l: &Live) -> Lamp {
    // An eye that goes from place to place does not carry the lamp along.
    let usual = Lamp {
        with_eye: s.eye.as_ref().is_none_or(|e| e.views.is_empty()),
        ..Lamp::default()
    };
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

// Gives each thing the place where it is a moment later. What is not there any more, or has begun its way again,
// has none.
fn led(now: &mut Cast, then: Cast) {
    let mut there: HashMap<u64, Thing> = then.tags.into_iter().zip(then.things).collect();
    for (t, tag) in now.things.iter_mut().zip(&now.tags) {
        let Some(o) = there.remove(tag) else { continue };
        let mesh = match o.mesh.points.len() == t.mesh.points.len() {
            true => o.mesh,
            false => t.mesh.clone(),
        };
        if o.place != t.place || !std::sync::Arc::ptr_eq(&mesh, &t.mesh) {
            t.then = Some((mesh, o.place));
        }
    }
}

// The scene of a stage at this moment. `fill` puts everything in it for a time.
pub fn scene(
    s: &Solid,
    l: &Live,
    room: &Room,
    mut fill: impl FnMut(&Live) -> Cast,
) -> (Scene, Cast) {
    let open = l.or(&s.shutter, 0.0) * FRAME;
    let mut cast = fill(l);
    let own = eye(s.eye.as_ref(), l, room, &cast);
    let mut then = None;
    if open > 0.0 {
        let to = Live {
            t: l.t + open / 2.0,
            ..*l
        };
        let later = fill(&to);
        then = Some(eye(s.eye.as_ref(), &to, room, &later).eye).filter(|e| *e != own.eye);
        led(&mut cast, later);
    }
    let scene = Scene {
        eye: own.eye,
        then,
        focus: focus(s.eye.as_ref(), l, &own, room, &cast),
        lamp: lamp(s, l),
        ground: floor(s, l, room.root, &cast),
        things: std::mem::take(&mut cast.things),
    };
    (scene, cast)
}
