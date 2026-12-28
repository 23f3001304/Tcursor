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
// How far before and behind the sharp point all is sharp too, in short sides of the picture.
const SHARP: [f32; 2] = [0.03, 0.12];

// What the eye of a stage has to know of it: how its units lie in the scene, the point it looks at when nothing is
// said, and how wide and high it is.
pub struct Room<'a> {
    pub root: &'a Place,
    pub mid: [f32; 2],
    pub size: [f32; 2],
    pub usual: Eye,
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

    // How far a thing reaches to the side, up and towards the eye, seen from where `e` looks.
    fn reach(&self, k: &Known, e: &Eye) -> P3 {
        let level = Place::turned([e.tip, 0.0, 0.0]).after(&Place::turned([0.0, e.turn, 0.0]));
        let mut reach = [0.0f32; 3];
        for c in 0..3 {
            let way = level.put(k.place.column(c));
            let half = k.size[c] / 2.0;
            reach = [0, 1, 2].map(|i| reach[i] + (way[i] * half).abs());
        }
        reach
    }

    // How near the eye goes so that a thing fills `much` of the stage.
    fn fits(&self, k: &Known, e: &Eye, much: f32) -> f32 {
        let reach = self.reach(k, e);
        let room = self.size.map(|v| v * self.unit() / 2.0);
        let [x, y] = [0, 1].map(|i| room[i] / reach[i].max(1e-4));
        (much * x.min(y)).clamp(0.05, 50.0)
    }
}

fn centre(k: &Known) -> P3 {
    k.place.column(3)
}

fn first(said: &Said, l: &Live, room: &Room, cast: &Cast) -> Eye {
    let usual = room.usual;
    let on = cast.find(&said.on, 0).filter(|_| !said.on.is_empty());
    let xyz = [&said.x, &said.y, &said.z];
    Eye {
        turn: l.or(&said.turn, usual.turn),
        tip: l.or(&said.tip, usual.tip),
        roll: l.or(&said.roll, usual.roll),
        zoom: l.or(&said.zoom, usual.zoom),
        near: l.or(&said.near, usual.near),
        at: match on {
            Some(k) => add(centre(k), room.shift(xyz, l)),
            None => room.point(xyz, l),
        },
    }
}

// Where a view looks from. What it does not say is as it was in the one before.
fn look(v: &Look, l: &Live, was: &Eye, room: &Room, cast: &Cast) -> Eye {
    let on = cast.find(&v.on, 0).filter(|_| !v.on.is_empty());
    let xyz = [&v.x, &v.y, &v.z];
    let mut e = Eye {
        turn: l.or(&v.turn, was.turn),
        tip: l.or(&v.tip, was.tip),
        roll: l.or(&v.roll, was.roll),
        zoom: was.zoom,
        near: l.or(&v.near, was.near),
        at: match on {
            Some(k) => add(centre(k), room.shift(xyz, l)),
            None if xyz.iter().all(|n| n.is_none()) => was.at,
            None => room.point(xyz, l),
        },
    };
    e.zoom = match (&v.zoom, on) {
        (Some(z), _) => l.num(z),
        (None, Some(k)) => room.fits(k, &e, l.or(&v.size, FILLS)),
        (None, None) => was.zoom,
    };
    e
}

// On the way from one view to the next.
fn going(a: &Eye, b: &Eye, q: f32) -> Eye {
    let m = |a: f32, b: f32| between(a, b, q);
    let far = long(sub(b.at, a.at)) * a.zoom.min(b.zoom);
    let back =
        1.0 + BACK * (far - 0.4).clamp(0.0, 1.0) * (q.clamp(0.0, 1.0) * std::f32::consts::PI).sin();
    Eye {
        turn: m(a.turn, b.turn),
        tip: m(a.tip, b.tip),
        roll: m(a.roll, b.roll),
        near: m(a.near, b.near),
        zoom: m(a.zoom.max(1e-3).ln(), b.zoom.max(1e-3).ln()).exp() / back,
        at: mix(a.at, b.at, q),
    }
}

// Never quite still, and never the same twice: slow waves that do not meet.
fn drifting(e: &mut Eye, much: f32, t: f32) {
    e.turn += much * 5.0 * (t * 0.37 + 0.3).sin();
    e.tip += much * 1.8 * (t * 0.27 + 1.1).sin();
    e.zoom *= 1.0 + much * 0.05 * (t * 0.23).sin();
}

// Where a stage is seen from at this moment.
pub fn eye(said: Option<&Said>, l: &Live, room: &Room, cast: &Cast) -> Eye {
    let Some(s) = said else {
        return Eye {
            at: room.point([&None; 3], l),
            ..room.usual
        };
    };
    let mut e = first(s, l, room, cast);
    for (i, v) in s.views.iter().enumerate() {
        let q = match i {
            0 => 1.0,
            _ => ((l.t - v.at) / v.secs.max(1e-3)).clamp(0.0, 1.0),
        };
        if q > 0.0 {
            e = going(&e, &look(v, l, &e, room, cast), ease(v.ease, q));
        }
    }
    let usual = if s.views.is_empty() { 0.0 } else { DRIFT };
    drifting(&mut e, l.or(&s.drift, usual), l.t);
    e
}

// What is sharp. None when all of it is.
pub fn focus(said: Option<&Said>, l: &Live, e: &Eye, room: &Room, cast: &Cast) -> Option<Focus> {
    let s = said?;
    let much = l.or(&s.focus, 0.0);
    let on = cast.find(&s.sharp, 0).filter(|_| !s.sharp.is_empty());
    let away = Place::turned([e.tip, 0.0, 0.0]).after(&Place::turned([0.0, e.turn, 0.0]));
    // Of a thing rather its front than its back.
    let thick = on.map_or(0.0, |k| room.reach(k, e)[2]);
    let deep = (thick * e.zoom * 0.6).clamp(SHARP[0], SHARP[1]);
    let front = (thick - deep / e.zoom.max(1e-3)).max(0.0) * 0.6;
    let far = l.or(&s.far, 0.0) * room.unit() - front;
    let at = add(
        on.map_or(e.at, centre),
        by(away.0[2][..3].try_into().ok()?, -far),
    );
    (much > 0.0 && dot(at, at).is_finite()).then_some(Focus { at, deep, much })
}
