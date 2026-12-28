use super::super::super::live::Live;
use super::super::cast::{Cast, Known};
use crate::edit::art::num::Num;
use crate::edit::art::part::stage::{Eye as Said, Look};
use crate::export::looks::core::space::mix as between;
use crate::export::looks::ink::free::act::ease::ease;
use crate::export::looks::solid::place::{add, by, dot, long, mix, sub, P3};
use crate::export::looks::solid::{Eye, Focus, Place};

// How much of the stage a thing fills that is looked at.
const FILLS: f32 = 0.55;
// On the way to something far away the eye steps back by up to this much.
const BACK: f32 = 0.55;
const DRIFT: f32 = 0.5;
// How far before and behind the sharp point all is sharp too, in short sides of the picture. A thing is sharp as a
// whole when it is not deeper than that.
const SHARP: [f32; 2] = [0.03, 0.5];

// What the eye of a stage has to know of it: how its units lie in the scene, the point it looks at when nothing is
// said, and how wide and high it is.
pub struct Room<'a> {
    pub root: &'a Place,
    pub mid: [f32; 2],
    pub size: [f32; 2],
    pub usual: Eye,
}

// Where the eye is, and how far what it looks at reaches towards it and away from it.
#[derive(Clone, Copy)]
pub struct Stand {
    pub eye: Eye,
    deep: f32,
}

// Turns the scene to how it lies before the eye.
fn level(e: &Eye) -> Place {
    Place::turned([e.tip, 0.0, 0.0]).after(&Place::turned([0.0, e.turn, 0.0]))
}

impl Room<'_> {
    fn unit(&self) -> f32 {
        long(self.root.column(0))
    }

    // So many units to the right, down and towards the viewer.
    fn shift(&self, [x, y, z]: [&Option<Num>; 3], l: &Live) -> P3 {
        let k = self.unit();
        [l.or(x, 0.0) * k, -l.or(y, 0.0) * k, l.or(z, 0.0) * k]
    }

    fn point(&self, [x, y, z]: [&Option<Num>; 3], l: &Live) -> P3 {
        let [mx, my] = self.mid;
        self.root.put([l.or(x, mx), -l.or(y, my), l.or(z, 0.0)])
    }

    // From the middle of a thing to its eight corners: to the side, up and towards the eye, seen from where `e` looks.
    fn corners(&self, k: &Known, e: &Eye, cast: &Cast) -> [P3; 8] {
        let level = level(e);
        let half = [k.size[0], k.size[1], cast.deep(k).1].map(|v| v / 2.0);
        let ways = [0, 1, 2].map(|c| by(level.put(k.place.column(c)), half[c]));
        std::array::from_fn(|n| {
            let one = |c: usize| by(ways[c], if n >> c & 1 == 0 { 1.0 } else { -1.0 });
            add(add(one(0), one(1)), one(2))
        })
    }

    // How far a thing reaches towards the eye.
    fn reach(&self, k: &Known, e: &Eye, cast: &Cast) -> f32 {
        let all = self.corners(k, e, cast);
        all.iter().fold(0.0, |v, p| v.max(p[2]))
    }

    fn stand(&self, eye: Eye, on: Option<&Known>, cast: &Cast) -> Stand {
        let deep = on.map_or(0.0, |k| self.reach(k, &eye, cast));
        Stand { eye, deep }
    }

    // How near the eye goes so that a thing fills `much` of the stage, and stays in it when the eye looks beside it.
    // A corner that is nearer looks further out.
    fn fits(&self, k: &Known, e: &Eye, much: f32, cast: &Cast) -> f32 {
        let room = self.size.map(|v| v * self.unit() / 2.0 * much);
        let aside = level(e).put(sub(cast.deep(k).0, e.at));
        let one = |p: &P3| {
            let p = add(*p, aside);
            [0, 1].map(|i| room[i] / (p[i].abs() + p[2] * e.near * room[i]).max(1e-4))
        };
        let all = self.corners(k, e, cast);
        let most = all.iter().flat_map(one).fold(f32::MAX, f32::min);
        most.clamp(0.05, 50.0)
    }
}

fn first(said: &Said, l: &Live, room: &Room, cast: &Cast) -> Stand {
    let usual = room.usual;
    let on = cast.find(&said.on, 0).filter(|_| !said.on.is_empty());
    let xyz = [&said.x, &said.y, &said.z];
    let eye = Eye {
        turn: l.or(&said.turn, usual.turn),
        tip: l.or(&said.tip, usual.tip),
        roll: l.or(&said.roll, usual.roll),
        zoom: l.or(&said.zoom, usual.zoom),
        near: l.or(&said.near, usual.near),
        at: match on {
            Some(k) => add(cast.deep(k).0, room.shift(xyz, l)),
            None => room.point(xyz, l),
        },
    };
    room.stand(eye, on, cast)
}

// Where a view looks from. What it does not say is as it was in the one before.
fn look(v: &Look, l: &Live, was: &Eye, room: &Room, cast: &Cast) -> Stand {
    let on = cast.find(&v.on, 0).filter(|_| !v.on.is_empty());
    let xyz = [&v.x, &v.y, &v.z];
    let mut e = Eye {
        turn: l.or(&v.turn, was.turn),
        tip: l.or(&v.tip, was.tip),
        roll: l.or(&v.roll, was.roll),
        zoom: was.zoom,
        near: l.or(&v.near, was.near),
        at: match on {
            Some(k) => add(cast.deep(k).0, room.shift(xyz, l)),
            None if xyz.iter().all(|n| n.is_none()) => was.at,
            None => room.point(xyz, l),
        },
    };
    e.zoom = match (&v.zoom, on) {
        (Some(z), _) => l.num(z),
        (None, Some(k)) => room.fits(k, &e, l.or(&v.size, FILLS), cast),
        (None, None) => was.zoom,
    };
    room.stand(e, on, cast)
}

// On the way from one view to the next.
fn going(from: &Stand, to: &Stand, q: f32) -> Stand {
    let m = |a: f32, b: f32| between(a, b, q);
    let (a, b) = (&from.eye, &to.eye);
    let far = long(sub(b.at, a.at)) * a.zoom.min(b.zoom);
    let back =
        1.0 + BACK * (far - 0.4).clamp(0.0, 1.0) * (q.clamp(0.0, 1.0) * std::f32::consts::PI).sin();
    let eye = Eye {
        turn: m(a.turn, b.turn),
        tip: m(a.tip, b.tip),
        roll: m(a.roll, b.roll),
        near: m(a.near, b.near),
        zoom: m(a.zoom.max(1e-3).ln(), b.zoom.max(1e-3).ln()).exp() / back,
        at: mix(a.at, b.at, q),
    };
    Stand {
        eye,
        deep: m(from.deep, to.deep),
    }
}

// Never quite still, and never the same twice: slow waves that do not meet.
fn drifting(e: &mut Eye, much: f32, t: f32) {
    e.turn += much * 5.0 * (t * 0.37 + 0.3).sin();
    e.tip += much * 1.8 * (t * 0.27 + 1.1).sin();
    e.zoom *= 1.0 + much * 0.05 * (t * 0.23).sin();
}

// Where a stage is seen from at this moment.
pub fn eye(said: Option<&Said>, l: &Live, room: &Room, cast: &Cast) -> Stand {
    let Some(s) = said else {
        let at = room.point([&None; 3], l);
        return room.stand(Eye { at, ..room.usual }, None, cast);
    };
    let mut e = first(s, l, room, cast);
    for (i, v) in s.views.iter().enumerate() {
        let q = match i {
            0 => 1.0,
            _ => ((l.t - v.at) / v.secs.max(1e-3)).clamp(0.0, 1.0),
        };
        if q > 0.0 {
            e = going(&e, &look(v, l, &e.eye, room, cast), ease(v.ease, q));
        }
    }
    let usual = if s.views.is_empty() { 0.0 } else { DRIFT };
    drifting(&mut e.eye, l.or(&s.drift, usual), l.t);
    e
}

// What is sharp: what is named, or what is looked at. None when all of it is.
pub fn focus(said: Option<&Said>, l: &Live, on: &Stand, room: &Room, cast: &Cast) -> Option<Focus> {
    let s = said?;
    let e = &on.eye;
    let much = l.or(&s.focus, 0.0);
    let named = cast.find(&s.sharp, 0).filter(|_| !s.sharp.is_empty());
    let deep = named.map_or(on.deep, |k| room.reach(k, e, cast));
    let far = l.or(&s.far, 0.0) * room.unit();
    let way = level(e).0[2][..3].try_into().ok()?;
    let at = add(named.map_or(e.at, |k| cast.deep(k).0), by(way, -far));
    let deep = (deep * e.zoom).clamp(SHARP[0], SHARP[1]);
    (much > 0.0 && dot(at, at).is_finite()).then_some(Focus { at, deep, much })
}
