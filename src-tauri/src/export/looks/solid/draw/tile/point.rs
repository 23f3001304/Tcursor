use super::super::super::light::surface::Stuff;
use super::super::super::light::tone::linear;
use super::super::super::place::{add, by, dot, sub, unit, P3};
use super::super::view::{plane, Corner, Face, Way};
use super::super::{Id, Set};
use super::cover::{moved, when, Mask, AT, NONE, SPOTS};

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

// A face as it lies on the picture at one time, with its corners.
struct On<'a> {
    face: &'a Face,
    corners: [&'a Corner; 3],
    sides: [[f32; 3]; 3],
    ways: Option<[Way; 3]>,
}

fn beside(m: [f32; 2], spot: usize) -> [f32; 2] {
    [m[0] + AT[spot][0], m[1] + AT[spot][1]]
}

impl On<'_> {
    fn of<'a>(set: &'a Set, id: Id) -> On<'a> {
        let seen = &set.seen[id[0] as usize];
        let face = &seen.faces[id[1] as usize];
        On {
            face,
            corners: face.corners.map(|i| &seen.corners[i as usize]),
            sides: face.sides,
            ways: seen.ways(face),
        }
    }

    // At the time when the pixel around `m` looks at it with one of its spots.
    fn at<'a>(set: &'a Set, id: Id, spot: usize, m: [f32; 2]) -> On<'a> {
        let mut on = On::of(set, id);
        if let Some(ways) = &on.ways {
            let spots = moved(on.corners.map(|c| c.spot), ways, when(ways, spot, m));
            on.sides = plane(spots).map_or(on.sides, |p| p.0);
        }
        on
    }

    // How much of each corner is in a point of the picture, and by what that was divided.
    fn shares(&self, [x, y]: [f32; 2]) -> (P3, f32) {
        let w = [0, 1, 2].map(|i| {
            let s = self.sides[i];
            ((s[0] * x + s[1] * y + s[2]) * self.corners[i].spot.one).max(0.0)
        });
        let all = w[0] + w[1] + w[2];
        match all > 1e-12 {
            true => (w.map(|v| v / all), all),
            false => ([1.0 / 3.0; 3], 0.0),
        }
    }

    fn uv(&self, w: P3) -> [f32; 2] {
        [0, 1].map(|k| (0..3).map(|i| self.corners[i].uv[k] * w[i]).sum())
    }

    // How the picture goes on at `uv` for one pixel to the right and for one down.
    fn across(&self, uv: [f32; 2], whole: f32) -> [[f32; 2]; 2] {
        if whole <= 0.0 {
            return [[0.0; 2]; 2];
        }
        [0, 1].map(|to| {
            let more = [0, 1, 2].map(|i| self.sides[i][to] * self.corners[i].spot.one);
            let all: f32 = more.iter().sum();
            let own = self.uv(more);
            [0, 1].map(|k| (own[k] - uv[k] * all) / whole)
        })
    }

    // How far it goes at `m`, in a part of the time.
    fn way(&self, ways: &[Way; 3], m: [f32; 2], part: f32) -> [f32; 2] {
        let w = self.shares(m).0;
        [0, 1].map(|k| (0..3).map(|i| ways[i][k] * w[i]).sum::<f32>() * 2.0 * part)
    }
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

    fn lying(set: &Set, id: Id, on: &On, at: [f32; 2]) -> Point {
        let (f, c) = (on.face, &on.corners);
        let (w, whole) = on.shares(at);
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
        if set.pictured(id) {
            p.uv = on.uv(w);
            p.across = on.across(p.uv, whole);
        }
        p
    }

    // What is seen of a face in the middle of the time.
    pub fn on(set: &Set, id: Id, m: [f32; 2]) -> Point {
        let on = On::of(set, id);
        let mut p = Point::lying(set, id, &on, m);
        if let Some(ways) = on.ways.filter(|_| set.pictured(id)) {
            p.passing(on.way(&ways, m, 1.0));
        }
        p
    }

    // What the pixel around `m` sees of a face with one of its spots.
    pub fn at(set: &Set, id: Id, spot: usize, m: [f32; 2]) -> Point {
        Point::lying(set, id, &On::at(set, id, spot, m), beside(m, spot))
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

    // A face that covers only a part of the pixel around `m`, seen in the middle of that part. `id` tells which face
    // of the thing lies at each of its spots.
    // INVARIANT: of something that moves each spot is looked up when it was seen. In the middle of the time the pixel
    // may lie beside the face, and beside one as thin as a hair nothing is known about it.
    pub fn over(set: &Set, id: impl Fn(usize) -> Id, mask: Mask, m: [f32; 2]) -> Point {
        let spots = || (0..SPOTS).filter(|s| mask >> s & 1 == 1);
        let n = mask.count_ones().max(1) as f32;
        let first = id(spots().next().unwrap_or(0));
        let Some(ways) = On::of(set, first).ways else {
            let on = |i: usize| m[i] + spots().map(|s| AT[s][i]).sum::<f32>() / n;
            return Point::on(set, first, [on(0), on(1)]);
        };
        let time = |s: &usize| when(&ways, *s, m);
        let middle = spots().min_by(|a, b| time(a).abs().total_cmp(&time(b).abs()));
        let middle = middle.unwrap_or(0);
        let mut p = Point::at(set, id(middle), middle, m);
        if set.pictured(first) {
            let (mut uv, mut ends) = ([0.0; 2], [f32::MAX, f32::MIN]);
            for s in spots() {
                let on = On::at(set, id(s), s, m);
                let own = on.uv(on.shares(beside(m, s)).0);
                uv = [0, 1].map(|i| uv[i] + own[i] / n);
                ends = [ends[0].min(time(&s)), ends[1].max(time(&s))];
            }
            p.uv = uv;
            // Only what went by while it was seen.
            let part = (ends[1] - ends[0]) / 2.0 + 1.0 / SPOTS as f32;
            p.passing(On::of(set, first).way(&ways, m, part));
        }
        p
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
        let p = Point::over(set, |s| list[ids[s] as usize], mask, m);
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
