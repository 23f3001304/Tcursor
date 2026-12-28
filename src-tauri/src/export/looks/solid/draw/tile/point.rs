use super::super::super::light::surface::Stuff;
use super::super::super::light::tone::linear;
use super::super::super::place::{add, by, dot, sub, unit, P3};
use super::super::{Id, Set};
use super::cover::{Mask, AT, NONE, SPOTS};

// Surfaces in one pixel that look less alike than this are lit one by one.
const ALIKE: f32 = 0.93;

// A point of a surface: where it is before the eye, which way it looks and what lies on it.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub thing: u32,
    pub at: P3,
    pub normal: P3,
    pub bend: f32,
    uv: [f32; 2],
    // How far the next pixel to the right and the next one below are on the picture.
    across: [[f32; 2]; 2],
}

impl Point {
    pub fn flat(thing: u32, at: P3, normal: P3) -> Point {
        Point {
            thing,
            at,
            normal,
            bend: 0.0,
            uv: [0.0; 2],
            across: [[0.0; 2]; 2],
        }
    }

    pub fn on(set: &Set, id: Id, [x, y]: [f32; 2]) -> Point {
        let seen = &set.seen[id[0] as usize];
        let f = &seen.faces[id[1] as usize];
        let c = f.corners.map(|i| &seen.corners[i as usize]);
        let share = |x: f32, y: f32, inside: bool| {
            let w = [0, 1, 2].map(|i| {
                let s = f.sides[i];
                let v = (s[0] * x + s[1] * y + s[2]) * c[i].spot.one;
                if inside {
                    v.max(0.0)
                } else {
                    v
                }
            });
            let all = w[0] + w[1] + w[2];
            match all.abs() > 1e-12 {
                true => w.map(|v| v / all),
                false => [1.0 / 3.0; 3],
            }
        };
        let w = share(x, y, true);
        let all = |v: [P3; 3]| [0, 1, 2].map(|k| v[0][k] * w[0] + v[1][k] * w[1] + v[2][k] * w[2]);
        let at = all(c.map(|c| c.at));
        let mut normal = unit(all(c.map(|c| c.normal)));
        // The inside of a body is lit like an outside.
        if dot(normal, f.way) < 0.0 {
            normal = by(normal, -1.0);
        }
        let to_eye = set.view.to_eye(at);
        let away = dot(normal, to_eye);
        if away < 0.02 {
            normal = unit(add(normal, by(to_eye, 0.02 - away)));
        }
        let mut p = Point {
            bend: f.bend,
            ..Point::flat(id[0], at, normal)
        };
        if set.scene.things[id[0] as usize].skin.picture.is_some() {
            let of = |w: P3| [0, 1].map(|k| (0..3).map(|i| c[i].uv[k] * w[i]).sum::<f32>());
            p.uv = of(w);
            let own = of(share(x, y, false));
            p.across = [share(x + 1.0, y, false), share(x, y + 1.0, false)].map(|w| {
                let n = of(w);
                [n[0] - own[0], n[1] - own[1]]
            });
            if let Some(ways) = seen.ways(f) {
                let way = [0, 1].map(|k| (0..3).map(|i| ways[i][k] * w[i] * 2.0).sum::<f32>());
                p.passing(way);
            }
        }
        p
    }

    // The picture goes by under a pixel by so many pixels, and all of that is seen in it.
    fn passing(&mut self, [x, y]: [f32; 2]) {
        let [a, b] = self.across;
        let way = [0, 1].map(|k| a[k] * x + b[k] * y);
        let beside = |v: [f32; 2]| (v[0] * way[1] - v[1] * way[0]).abs();
        let long = |v: [f32; 2]| v[0].hypot(v[1]);
        if long(way) > long(a).max(long(b)) {
            self.across = [way, if beside(a) > beside(b) { a } else { b }];
        }
    }

    // A face that covers only a part of the pixel around `m`, seen in the middle of that part.
    pub fn over(set: &Set, id: Id, mask: Mask, m: [f32; 2]) -> Point {
        let n = mask.count_ones().max(1) as f32;
        let on = |i: usize| {
            let all = (0..SPOTS).filter(|s| mask >> s & 1 == 1).map(|s| AT[s][i]);
            m[i] + all.sum::<f32>() / n
        };
        Point::on(set, id, [on(0), on(1)])
    }

    // On the same surface, close enough to share its light.
    pub fn beside(&self, o: &Point) -> bool {
        let flat = dot(sub(self.at, o.at), o.normal).abs();
        self.thing == o.thing && dot(self.normal, o.normal) > 0.6 && flat < 0.01
    }

    // Also looking nearly the same way.
    pub fn alike(&self, o: &Point) -> bool {
        self.beside(o) && dot(self.normal, o.normal) > ALIKE
    }

    // Whether a face goes on where this point lies.
    pub fn near(&self, set: &Set, id: Id) -> bool {
        let seen = &set.seen[id[0] as usize];
        let f = &seen.faces[id[1] as usize];
        let on = seen.corners[f.corners[0] as usize].at;
        dot(self.normal, f.way) > 0.97 && dot(sub(self.at, on), f.way).abs() < 0.01
    }

    pub fn stuff(&self, set: &Set) -> Stuff {
        let mut s = set.stuff[self.thing as usize];
        let skin = &set.scene.things[self.thing as usize].skin;
        if let Some(p) = &skin.picture {
            let c = p.colour(self.uv, self.across[0], self.across[1]);
            // What is see-through in the picture shows the colour below it, or nothing.
            let k = if skin.holes { 1.0 } else { c[3] };
            s.tone = [0, 1, 2].map(|i| s.tone[i] * (1.0 - k) + linear(c[i]) * k);
            s.here = if skin.holes { c[3] } else { 1.0 };
        }
        s
    }

    fn joined(&self, o: &Point, k: f32) -> Point {
        let two = |a: [f32; 2], b: [f32; 2]| [0, 1].map(|i| a[i] + (b[i] - a[i]) * k);
        Point {
            thing: self.thing,
            at: add(by(self.at, 1.0 - k), by(o.at, k)),
            normal: unit(add(by(self.normal, 1.0 - k), by(o.normal, k))),
            bend: self.bend.max(o.bend),
            uv: two(self.uv, o.uv),
            across: [
                two(self.across[0], o.across[0]),
                two(self.across[1], o.across[1]),
            ],
        }
    }
}

// Whether two faces that are seen in a pixel can be lit as one. Of a thing that moves a lot of them pass by, and
// nobody sees the difference between two that look nearly the same way.
fn same(set: &Set, list: &[Id], a: u32, b: u32) -> bool {
    if a == b || a == NONE {
        return a == b;
    }
    let [a, b] = [a, b].map(|i| list[i as usize]);
    let seen = &set.seen[a[0] as usize];
    let way = |id: Id| seen.faces[id[1] as usize].way;
    a[0] == b[0] && !seen.ways.is_empty() && dot(way(a), way(b)) > ALIKE
}

// What is seen in a pixel around `m`, with the spots each covers. Small faces of one round surface
// are one.
pub fn groups(set: &Set, list: &[Id], ids: &[u32; SPOTS], m: [f32; 2]) -> Vec<(Point, Mask)> {
    let mut out: Vec<(Point, Mask)> = Vec::with_capacity(4);
    let mut done: Mask = 0;
    for s in 0..SPOTS {
        if done >> s & 1 == 1 || ids[s] == NONE {
            continue;
        }
        let mask = (s..SPOTS).fold(0, |a, i| a | (same(set, list, ids[i], ids[s]) as Mask) << i);
        done |= mask;
        let p = Point::over(set, list[ids[s] as usize], mask, m);
        let like =
            |(o, _): &&mut (Point, Mask)| o.thing == p.thing && dot(o.normal, p.normal) > ALIKE;
        match out.iter_mut().find(like) {
            Some((o, all)) => {
                let (a, b) = (all.count_ones() as f32, mask.count_ones() as f32);
                *o = o.joined(&p, b / (a + b));
                *all |= mask;
            }
            None => out.push((p, mask)),
        }
    }
    out
}
