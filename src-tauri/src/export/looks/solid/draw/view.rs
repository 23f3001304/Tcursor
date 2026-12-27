use super::super::place::{add, by, cross, dot, lean, sub, unit, Place, P3};
use super::super::scene::{Eye, Scene};
use rayon::prelude::*;

// How far away the eye is for the strongest perspective, in short sides of the picture.
const CLOSEST: f32 = 1.2;
// What comes nearer to the eye than this part of its distance is cut off.
const NEAREST: f32 = 0.04;
const FURTHEST: f32 = 1e6;

// From the world to what is seen: x to the right and y up in short sides of the picture from its
// middle, z towards the eye.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub place: Place,
    // How the world is turned, and how it is without the turn around its upright axis.
    pub turned: Place,
    pub level: Place,
    // One over the distance of the eye. 0 for no perspective.
    pub near: f32,
    pub half: [f32; 2],
    pub unit: f32,
}

impl View {
    pub fn of(e: &Eye, w: usize, h: usize) -> View {
        let own = |v: f32, or: f32| if v.is_finite() { v } else { or };
        let tip = Place::turned([own(e.tip, 0.0), 0.0, 0.0]);
        let roll = Place::turned([0.0, 0.0, own(e.roll, 0.0)]);
        let round = Place::turned([0.0, own(e.turn, 0.0), 0.0]);
        let level = roll.after(&tip);
        let turned = level.after(&round);
        let zoom = own(e.zoom, 1.0).clamp(1e-4, 1e4);
        let to_middle = Place::at(by(e.at.map(|v| own(v, 0.0)), -1.0));
        View {
            place: Place::sized([zoom; 3]).after(&turned).after(&to_middle),
            turned,
            level,
            near: own(e.near, 0.0).clamp(0.0, 1.0) / CLOSEST,
            half: [w as f32 / 2.0, h as f32 / 2.0],
            unit: w.min(h) as f32,
        }
    }

    // The way from a point to the eye.
    pub fn to_eye(&self, p: P3) -> P3 {
        match self.near > 1e-4 {
            true => unit(sub([0.0, 0.0, 1.0 / self.near], p)),
            false => [0.0, 0.0, 1.0],
        }
    }

    fn seen(&self, p: P3) -> Spot {
        let one = 1.0 / (1.0 - p[2] * self.near);
        Spot {
            x: self.half[0] + p[0] * one * self.unit,
            y: self.half[1] - p[1] * one * self.unit,
            one,
            deep: p[2] * one,
        }
    }

    // The ray through a pixel: where it starts and which way it goes.
    pub fn ray(&self, x: f32, y: f32) -> [P3; 2] {
        let on = [
            (x - self.half[0]) / self.unit,
            (self.half[1] - y) / self.unit,
            0.0,
        ];
        match self.near > 1e-4 {
            true => {
                let eye = [0.0, 0.0, 1.0 / self.near];
                [eye, unit(sub(on, eye))]
            }
            false => [add(on, [0.0, 0.0, 1e3]), [0.0, 0.0, -1.0]],
        }
    }
}

impl Eye {
    // Where a point of the scene lies on a picture of this size, from its top left corner. None
    // when it is behind the eye.
    pub fn spot(&self, p: P3, w: usize, h: usize) -> Option<[f32; 2]> {
        let v = View::of(self, w, h);
        let at = v.place.put(p);
        let s = v.seen(at);
        (1.0 - at[2] * v.near > NEAREST).then_some([s.x, s.y])
    }
}

// A corner on the picture. `one` and `deep` run in a straight line from pixel to pixel; `deep` is
// larger the nearer it is.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
    pub one: f32,
    pub deep: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Corner {
    pub at: P3,
    pub normal: P3,
    pub uv: [f32; 2],
    pub spot: Spot,
}

// A face on the picture. `sides` are 0 on each side of it and larger inside: x, y and a constant.
// `deep` is its depth in the same way.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub corners: [u32; 3],
    pub sides: [[f32; 3]; 3],
    pub deep: [f32; 3],
    pub depths: [f32; 2],
    pub room: [f32; 4],
    // How much nearer the round surface is than the flat face, for each two of its sides
    // multiplied.
    pub round: [f32; 3],
    // How much its normals turn from one pixel to the next, squared.
    pub bend: f32,
    // The way it really looks, towards the eye.
    pub way: P3,
}

// One thing as it is seen: all its corners, and the faces that can be on the picture.
#[derive(Default)]
pub struct Seen {
    pub corners: Vec<Corner>,
    pub faces: Vec<Face>,
}

// INVARIANT: a side is worked out from the same end by both faces that share it, so the two results
// are the same number with the other sign and no point falls between them.
fn side(a: Spot, b: Spot) -> [f32; 3] {
    let swap = (b.x, b.y) < (a.x, a.y);
    let (p, q) = if swap { (b, a) } else { (a, b) };
    let (x, y) = (p.y - q.y, q.x - p.x);
    let one = [x, y, -(x * p.x + y * p.y)];
    if swap {
        one.map(|v| -v)
    } else {
        one
    }
}

// `front` is the sign of the outside, 0 to see both sides.
fn face(corners: [u32; 3], c: [&Corner; 3], front: f32) -> Option<Face> {
    let s = c.map(|c| c.spot);
    let area = (s[1].x - s[0].x) * (s[2].y - s[0].y) - (s[1].y - s[0].y) * (s[2].x - s[0].x);
    if !area.is_finite() || area.abs() < 1e-7 || area * front > 0.0 {
        return None;
    }
    let flip = if area < 0.0 { -1.0 } else { 1.0 };
    let sides = [(1, 2), (2, 0), (0, 1)].map(|(a, b)| side(s[a], s[b]).map(|v| v * flip));
    let deep = [0, 1, 2].map(|k| (0..3).map(|i| sides[i][k] * s[i].deep).sum::<f32>() / area.abs());
    let ends = |f: fn(&Spot) -> f32| {
        let all = s.map(|s| f(&s));
        (
            all.iter().copied().fold(f32::MAX, f32::min),
            all.iter().copied().fold(f32::MIN, f32::max),
        )
    };
    let ((x0, x1), (y0, y1), (d0, d1)) = (ends(|s| s.x), ends(|s| s.y), ends(|s| s.deep));
    let bend = [(0, 1), (1, 2), (2, 0)].map(|(a, b)| {
        let n = sub(c[a].normal, c[b].normal);
        let far = (s[a].x - s[b].x).powi(2) + (s[a].y - s[b].y).powi(2);
        (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]) / far.max(1.0)
    });
    let way = unit(cross(sub(c[1].at, c[0].at), sub(c[2].at, c[0].at)));
    let rise = |a: &Corner, b: &Corner| {
        let n = a.normal;
        -dot(sub(b.at, a.at), n) / n[2].abs().max(0.3) * 0.5 * a.spot.one * a.spot.one
    };
    let round = [(1, 2), (2, 0), (0, 1)]
        .map(|(a, b)| (rise(c[a], c[b]) + rise(c[b], c[a])) / (area * area));
    Some(Face {
        corners,
        sides,
        deep,
        depths: [d0, d1],
        room: [x0, y0, x1, y1],
        round,
        bend: bend.into_iter().fold(0.0, f32::max),
        way: if area < 0.0 { way } else { by(way, -1.0) },
    })
}

fn between(a: &Corner, b: &Corner, t: f32, v: &View) -> Corner {
    let mix = |a: f32, b: f32| a + (b - a) * t;
    let at = [0, 1, 2].map(|i| mix(a.at[i], b.at[i]));
    Corner {
        at,
        normal: [0, 1, 2].map(|i| mix(a.normal[i], b.normal[i])),
        uv: [0, 1].map(|i| mix(a.uv[i], b.uv[i])),
        spot: v.seen(at),
    }
}

// What is left of a face in front of the eye, as new corners in order.
fn cut(c: [&Corner; 3], v: &View) -> Vec<Corner> {
    let front = |c: &Corner| 1.0 - c.at[2] * v.near - NEAREST;
    let mut out = Vec::with_capacity(4);
    for i in 0..3 {
        let (a, b) = (c[i], c[(i + 1) % 3]);
        let (fa, fb) = (front(a), front(b));
        if fa > 0.0 {
            out.push(*a);
        }
        if (fa > 0.0) != (fb > 0.0) {
            out.push(between(a, b, fa / (fa - fb), v));
        }
    }
    out
}

fn one(scene: &Scene, i: usize, v: &View) -> Seen {
    let t = &scene.things[i];
    if !t.mesh.sound() || !t.place.sound() || t.skin.alpha <= 0.002 {
        return Seen::default();
    }
    let place = v.place.after(&t.place);
    let turned = place.leaning();
    let uv = |i: usize| t.mesh.uv.get(i).copied().unwrap_or_default();
    let all = t.mesh.points.iter().zip(&t.mesh.normals).enumerate();
    let mut corners: Vec<Corner> = all
        .map(|(i, (p, n))| {
            let at = place.put(*p);
            Corner {
                at,
                normal: lean(&turned, *n),
                uv: uv(i),
                spot: v.seen(at),
            }
        })
        .collect();
    // Something without an end would leave no light for the others.
    if corners
        .iter()
        .flat_map(|c| c.at)
        .any(|v| v.is_nan() || v.abs() > FURTHEST)
    {
        return Seen::default();
    }
    let mut faces = Vec::with_capacity(t.mesh.faces.len());
    let front = match t.mesh.closed && t.skin.alpha >= 0.995 && !t.skin.holes {
        true if place.mirrored() => -1.0,
        true => 1.0,
        false => 0.0,
    };
    let whole = |c: &Corner| 1.0 - c.at[2] * v.near > NEAREST;
    for f in &t.mesh.faces {
        let c = f.map(|i| corners[i as usize]);
        let near = c.iter().filter(|c| whole(c)).count();
        if near == 3 {
            faces.extend(face(*f, [&c[0], &c[1], &c[2]], front));
        } else if near > 0 {
            let left = cut([&c[0], &c[1], &c[2]], v);
            let from = corners.len() as u32;
            for k in 2..left.len() {
                let of = [0, k - 1, k];
                let ids = of.map(|k| from + k as u32);
                faces.extend(face(ids, of.map(|k| &left[k]), front));
            }
            corners.extend(left);
        }
    }
    let [w, h] = v.half.map(|v| v * 2.0);
    faces.retain(|f| f.room[2] > 0.0 && f.room[3] > 0.0 && f.room[0] < w && f.room[1] < h);
    Seen { corners, faces }
}

pub fn seen(scene: &Scene, v: &View) -> Vec<Seen> {
    let all = 0..scene.things.len();
    all.into_par_iter().map(|i| one(scene, i, v)).collect()
}
