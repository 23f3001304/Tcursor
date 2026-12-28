pub mod around;
pub mod eye;
pub mod name;
pub mod pin;

use super::super::live::Live;
use super::cast::Cast;
use crate::edit::art::part::stage::Solid;
use crate::export::looks::solid::{Cove, Ground, Lamp, Scene, Thing};
use eye::{eye, focus, Room};
use std::collections::HashMap;

// How long a stage is open for each picture at the most, in seconds.
const FRAME: f32 = 1.0 / 30.0;

fn lamp(s: &Solid, l: &Live) -> Lamp {
    // An eye that goes from place to place does not carry the lamp along, and nobody carries a studio.
    let still = s.eye.as_ref().is_none_or(|e| e.views.is_empty());
    let studio = s.floor.as_ref().is_some_and(|f| !f.fill.is_empty());
    let usual = Lamp {
        with_eye: still && !studio,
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

fn floor(s: &Solid, l: &Live, room: &Room, cast: &Cast) -> Option<Ground> {
    let f = s.floor.as_ref()?;
    let high = |y: f32| room.root.put([0.0, -y, 0.0])[1];
    let cove = l.tone(&f.fill).map(|(tone, _)| Cove {
        tone,
        mirror: l.or(&f.mirror, 0.0),
    });
    let usual = Ground::default();
    Some(Ground {
        high: match (&f.y, cast.lowest()) {
            (Some(y), _) => high(l.num(y)),
            (None, Some(low)) => low,
            // The floor of a studio is also seen when nothing stands on it.
            _ => cove.map(|_| high(room.mid[1] * 2.0))?,
        },
        alpha: l.or(&f.alpha, usual.alpha),
        cove,
        ..usual
    })
}

// Gives each thing the place where it is a moment later. What is not there any more, or has begun its way again,
// has none.
fn led(now: &mut Cast, then: Cast) {
    let (cut, other) = (now.cut(), then.cut());
    let all = then.things.into_iter().zip(other);
    let mut there: HashMap<u64, (Thing, bool)> = then.tags.into_iter().zip(all).collect();
    for ((t, tag), cut) in now.things.iter_mut().zip(&now.tags).zip(cut) {
        let Some((o, other)) = there.remove(tag) else {
            continue;
        };
        // A cut that travels gives new corners each time, now and then just as many.
        let same = !cut && !other && o.mesh.points.len() == t.mesh.points.len();
        let mesh = match same {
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
        ground: floor(s, l, room, &cast),
        things: std::mem::take(&mut cast.things),
    };
    (scene, cast)
}

#[cfg(test)]
mod tests {
    use super::super::super::part::due::Over;
    use super::super::super::places::Places;
    use super::super::tests::art;
    use super::*;
    use crate::export::looks::solid::place::{long, sub};
    use crate::export::looks::solid::Place;
    use serde_json::json;

    #[test]
    fn a_body_that_stands_still_does_not_smear_when_its_cut_travels() {
        let own = art(
            json!([{"id": "s", "kind": "stage", "w": 1600, "h": 900, "parts": [
                {"kind": "solid", "shape": "tube", "x": 530, "y": 200, "w": 540, "h": 470, "deep": 540,
                    "round": 64, "shell": 14, "cut": {"x": -10, "z": [[0, 30], [1.5, -272]], "fill": "accent"}}
            ]}]),
        );
        let at = |t: f32| {
            let l = Live::of(&own, t, 8.0);
            let over = Over::default();
            let mut cast = Cast::default();
            let on = [0.0, 0.0, 1600.0, 900.0];
            cast.stage(&Places::of(&l), &own.parts[0], &l, over, &Place::STILL, on);
            cast
        };
        for i in 0..90 {
            let t = i as f32 / 60.0;
            let mut now = at(t);
            led(&mut now, at(t + 0.008));
            for thing in &now.things {
                let Some((mesh, place)) = &thing.then else {
                    continue;
                };
                let all = thing.mesh.points.iter().zip(&mesh.points);
                let far = all.map(|(a, b)| long(sub(place.put(*b), thing.place.put(*a))));
                let most = far.fold(0.0, f32::max);
                assert!(most < 3.0, "{most} at {t}");
            }
        }
    }
}
