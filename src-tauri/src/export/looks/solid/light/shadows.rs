use super::super::draw::view::{Seen, View};
use super::super::last::{Last, Same};
use super::super::place::{Place, P3};
use super::super::scene::{Scene, Thing};
use super::map::{Caster, Map};
use super::studio::LAMPS;
use super::tone::within;
use rayon::prelude::*;
use std::sync::Arc;

const LAMP_MAP: usize = 256;
const ROOM_MAP: usize = 128;

// What the shadows in a room depend on: its bodies with their places and opacity, and where the light comes from.
#[derive(Clone, PartialEq)]
struct Key {
    things: Vec<(Same, Place, f32)>,
    lamp: [f32; 3],
}

// The scene as every lamp sees it.
#[derive(Default)]
pub struct Shadows {
    pub maps: Arc<Vec<Map>>,
    // From what the eye sees back to the room, when the lamps stand in that.
    back: Option<[Place; 2]>,
}

fn maps(casters: &[Caster], ways: &[P3]) -> Arc<Vec<Map>> {
    let side = |i: usize| if i < LAMPS { LAMP_MAP } else { ROOM_MAP };
    let all = ways.par_iter().enumerate();
    Arc::new(
        all.map(|(i, way)| Map::of(*way, side(i), casters))
            .collect(),
    )
}

impl Shadows {
    // `ways` are the ways to the lamps as the eye sees them.
    pub fn of(scene: &Scene, v: &View, seen: &[Seen], ways: &[P3]) -> Shadows {
        let all = scene.things.iter().zip(seen);
        let all: Vec<(&Thing, &Seen)> = all.filter(|(_, s)| !s.corners.is_empty()).collect();
        if all.is_empty() {
            return Shadows::default();
        }
        let casters = |on: &dyn Fn(usize) -> Vec<P3>| -> Vec<Caster> {
            let things = all.iter().map(|(t, _)| *t).enumerate();
            things
                .map(|(i, t)| Caster {
                    corners: on(i),
                    mesh: &t.mesh,
                    alpha: within(t.skin.alpha, 1.0),
                    mirrored: t.place.mirrored(),
                })
                .collect()
        };
        if scene.lamp.with_eye {
            let own = |i: usize| all[i].1.corners.iter().map(|c| c.at).collect();
            return Shadows {
                maps: maps(&casters(&own), ways),
                back: None,
            };
        }
        // The eye goes around, but the room stands still, and with it the shadows.
        static KEPT: Last<Key, Arc<Vec<Map>>> = Last::new(3);
        let l = &scene.lamp;
        let key = Key {
            things: all
                .iter()
                .map(|(t, _)| (Same(t.mesh.clone()), t.place, t.skin.alpha))
                .collect(),
            lamp: [l.turn, l.up, l.soft],
        };
        let turned = v.turned.undone();
        let maps = KEPT.of(key, |_| {
            let own = |i: usize| {
                let t = all[i].0;
                t.mesh.points.iter().map(|p| t.place.put(*p)).collect()
            };
            let ways: Vec<P3> = ways.iter().map(|w| turned.put(*w)).collect();
            maps(&casters(&own), &ways)
        });
        Shadows {
            maps,
            back: Some([v.place.undone(), turned]),
        }
    }

    // A point and the way it looks, as the lamps see them.
    pub fn on(&self, p: P3, n: P3) -> [P3; 2] {
        match &self.back {
            None => [p, n],
            Some([place, turned]) => [place.put(p), turned.put(n)],
        }
    }
}
