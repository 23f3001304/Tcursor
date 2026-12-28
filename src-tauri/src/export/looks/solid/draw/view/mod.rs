mod face;
mod ways;

use super::super::place::{add, by, lean, sub, unit, Place, P3};
use super::super::scene::{Eye, Scene};
use face::{cut, face};
use rayon::prelude::*;
use ways::{along, ways};

pub use face::{plane, Face};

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
    // Where the middle of the picture lies, and how long one unit is, in pixels.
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

    // The same picture, but only what lies to the right of and below a pixel of it.
    pub fn from_pixel(self, [x, y]: [usize; 2]) -> View {
        let [a, b] = self.half;
        View {
            half: [a - x as f32, b - y as f32],
            ..self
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

    // Where a point is on the picture. None when it is behind the eye.
    pub fn spot(&self, p: P3) -> Option<[f32; 2]> {
        let s = self.seen(p);
        (1.0 - p[2] * self.near > NEAREST).then_some([s.x, s.y])
    }

    // Where the eye is that sees a point.
    pub fn from(&self, p: P3) -> P3 {
        match self.near > 1e-4 {
            true => [0.0, 0.0, 1.0 / self.near],
            false => add(p, [0.0, 0.0, 1e2]),
        }
    }

    // How deep a plane through `at` is that looks towards `up`, for each pixel: x, y and a constant.
    pub fn plane(&self, at: P3, up: P3) -> P3 {
        let far = up[0] * at[0] + up[1] * at[1] + up[2] * at[2];
        let k = up[2] - far * self.near;
        let k = 1.0 / if k.abs() < 1e-6 { 1e-6 } else { k };
        let (x, y) = (-up[0] * k / self.unit, up[1] * k / self.unit);
        [x, y, far * k - x * self.half[0] - y * self.half[1]]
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
        v.spot(v.place.put(p))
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

// How far a corner goes on the picture while it is shown, to the right, down and nearer, from the middle of that
// time to its end.
pub type Way = [f32; 3];

// One thing as it is seen: all its corners, and the faces that can be on the picture.
#[derive(Default)]
pub struct Seen {
    pub corners: Vec<Corner>,
    pub faces: Vec<Face>,
    // The depth of its nearest corner.
    pub nearest: f32,
    // The way of each corner. Empty when nothing of it moves.
    pub ways: Vec<Way>,
}

impl Seen {
    // The ways of the corners of a face, when it moves.
    pub fn ways(&self, f: &Face) -> Option<[Way; 3]> {
        let ways = f.corners.map(|i| self.ways.get(i as usize));
        match ways {
            [Some(a), Some(b), Some(c)] => Some([*a, *b, *c]),
            _ => None,
        }
    }
}

fn one(scene: &Scene, i: usize, v: &View, then: Option<&View>, [w, h]: [f32; 2]) -> Seen {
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
    let ways = match (then, &t.then) {
        (None, None) => vec![],
        _ => ways(t, v, then.unwrap_or(v), &corners),
    };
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
    faces.iter_mut().for_each(|f| along(f, &ways));
    faces.retain(|f| f.room[2] > 0.0 && f.room[3] > 0.0 && f.room[0] < w && f.room[1] < h);
    let nearest = faces.iter().fold(f32::MIN, |d, f| d.max(f.depths[1]));
    Seen {
        corners,
        faces,
        nearest,
        ways,
    }
}

// `then` is the view at the end of the time that the picture shows.
pub fn seen(scene: &Scene, v: &View, then: Option<&View>, size: [usize; 2]) -> Vec<Seen> {
    let size = size.map(|v| v as f32);
    let all = 0..scene.things.len();
    all.into_par_iter()
        .map(|i| one(scene, i, v, then, size))
        .collect()
}
