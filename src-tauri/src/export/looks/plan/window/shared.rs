use crate::export::looks::catalog::Place;
use crate::export::looks::core::space::{mix, Pose, FLAT, P2};
use crate::export::looks::core::state::Hit;
use crate::export::looks::core::together::together;
use crate::export::looks::plan::told::Told;

// What several looks say about the window together.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shared {
    pub pose: Pose,
    pub slab: f32,
    pub back: f32,
    pub dark: f32,
    pub far: f32,
    pub sheen: f32,
    pub sheen_at: f32,
    pub drift: P2,
    pub hand: f32,
    pub lifted: f32,
    pub show: f32,
    // The window has to be drawn anew: it is no longer where the recording puts it.
    pub posed: bool,
}

pub fn moves_window(t: &Told) -> bool {
    let s = &t.state;
    t.is_shape()
        || s.pose.is_some()
        || s.slab > 0.0
        || s.back > 0.0
        || s.dark > 0.0
        || s.far != 1.0
        || s.drift != [0.0; 2]
}

// Each look comes with how much of it counts, from 0 to 1. `mid` is the middle of the window.
// INVARIANT: a look that starts or ends changes nothing at that moment, so every part of this has to
// go to its rest when a look goes to its own.
pub fn share(all: &[(&Told, f32)], mid: P2) -> Shared {
    let mut out = Shared {
        pose: FLAT,
        slab: 0.0,
        back: 0.0,
        dark: 0.0,
        far: 1.0,
        sheen: 0.0,
        sheen_at: 0.0,
        drift: [0.0; 2],
        hand: 1.0,
        lifted: 0.0,
        show: 0.0,
        posed: false,
    };
    let (mut poses, mut sheens) = (Vec::new(), 0.0);
    for &(t, k) in all.iter().filter(|(t, _)| t.place() != Place::Cut) {
        let s = &t.state;
        out.hand = out.hand.min(s.hand);
        if !moves_window(t) {
            continue;
        }
        out.posed = true;
        out.show = out.show.max(t.live.edge(t.live.gear.join));
        out.slab = out.slab.max(s.slab * k);
        out.back = out.back.max(s.back * k);
        out.dark = out.dark.max(s.dark * t.show() * k);
        out.far = out.far.max(mix(1.0, s.far, k));
        out.drift = [0, 1].map(|i| out.drift[i] + s.drift[i] * k);
        out.sheen = out.sheen.max(s.sheen * k);
        out.sheen_at += s.sheen_at * s.sheen * k;
        sheens += s.sheen * k;
        if let Some(p) = s.pose {
            poses.push((p.part(k), t.live.gear.loose));
        }
        if s.pose.is_some() || !t.live.gear.mesh.is_empty() {
            out.lifted = out.lifted.max(t.lifted() * k);
        }
    }
    out.sheen_at /= if sheens > 0.0 { sheens } else { 1.0 };
    out.pose = together(&poses, mid);
    out
}

// When the window has left its place, what happens on it is gathered around its middle. `k` is how much.
pub fn gathered(hits: &[Hit], win: P2, k: f32) -> Vec<Hit> {
    let pull = |v: f32, mid: f32| mid + (v - mid) * mix(1.0, 0.12, k);
    hits.iter()
        .map(|h| Hit {
            at: [pull(h.at[0], win[0] / 2.0), pull(h.at[1], win[1] / 2.0)],
            age: h.age,
        })
        .collect()
}

#[cfg(test)]
#[path = "shared_tests.rs"]
mod tests;
