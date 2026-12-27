use super::super::place::{lean, Place, P3};
use super::super::scene::Mesh;
use super::{Part, Pull};
use rayon::prelude::*;

type Turn = [f32; 4];

// A place in the three parts that a clip moves on their own.
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    pub at: P3,
    pub turn: Turn,
    pub size: P3,
    // Some files give a whole place at once. Then this is it, and the others change nothing.
    pub fixed: Option<Place>,
}

impl Default for Stand {
    fn default() -> Self {
        Stand {
            at: [0.0; 3],
            turn: [0.0, 0.0, 0.0, 1.0],
            size: [1.0; 3],
            fixed: None,
        }
    }
}

impl Stand {
    fn place(&self) -> Place {
        let own = Place::at(self.at)
            .after(&Place::spun(self.turn))
            .after(&Place::sized(self.size));
        match self.fixed {
            Some(f) => f.after(&own),
            None => own,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    Step,
    Line,
    Curve,
}

#[derive(Clone, Debug)]
pub enum Values {
    At(Vec<P3>),
    Turn(Vec<Turn>),
    Size(Vec<P3>),
}

// How one part moves in a clip. A curve has three values for each time: how it comes in, where it
// is and how it goes out.
#[derive(Clone, Debug)]
pub struct Track {
    pub part: usize,
    pub way: Way,
    pub times: Vec<f32>,
    pub values: Values,
}

fn between<const N: usize>(a: [f32; N], b: [f32; N], t: f32) -> [f32; N] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

// The shorter way from one turn to the other, always equally fast.
fn swung(a: Turn, b: Turn, t: f32) -> Turn {
    let d: f32 = (0..4).map(|i| a[i] * b[i]).sum();
    let (d, b) = if d < 0.0 { (-d, b.map(|v| -v)) } else { (d, b) };
    if d > 0.9995 {
        return between(a, b, t);
    }
    let w = d.clamp(-1.0, 1.0).acos();
    let (p, q) = (((1.0 - t) * w).sin() / w.sin(), (t * w).sin() / w.sin());
    std::array::from_fn(|i| a[i] * p + b[i] * q)
}

impl Track {
    fn value<const N: usize>(
        &self,
        all: &[[f32; N]],
        t: f32,
        line: impl Fn([f32; N], [f32; N], f32) -> [f32; N],
    ) -> Option<[f32; N]> {
        let n = self.times.len();
        let (each, mid) = if self.way == Way::Curve {
            (3, 1)
        } else {
            (1, 0)
        };
        let get = |i: usize, k: usize| all.get(i * each + k).copied();
        let next = self.times.partition_point(|v| *v <= t);
        if next == 0 || next == n {
            return get(next.max(1) - 1, mid);
        }
        let (t0, t1) = (self.times[next - 1], self.times[next]);
        let gap = (t1 - t0).max(1e-9);
        let k = ((t - t0) / gap).clamp(0.0, 1.0);
        let (a, b) = (get(next - 1, mid)?, get(next, mid)?);
        Some(match self.way {
            Way::Step => a,
            Way::Line => line(a, b, k),
            Way::Curve => {
                let (out, into) = (get(next - 1, 2)?, get(next, 0)?);
                let (k2, k3) = (k * k, k * k * k);
                let f = [
                    2.0 * k3 - 3.0 * k2 + 1.0,
                    k3 - 2.0 * k2 + k,
                    3.0 * k2 - 2.0 * k3,
                    k3 - k2,
                ];
                std::array::from_fn(|i| {
                    a[i] * f[0] + out[i] * f[1] * gap + b[i] * f[2] + into[i] * f[3] * gap
                })
            }
        })
    }

    fn put(&self, s: &mut Stand, t: f32) {
        match &self.values {
            Values::At(v) => s.at = self.value(v, t, between).unwrap_or(s.at),
            Values::Size(v) => s.size = self.value(v, t, between).unwrap_or(s.size),
            Values::Turn(v) => s.turn = self.value(v, t, swung).unwrap_or(s.turn),
        }
    }
}

// Where every part is in the model.
pub fn places(
    parts: &[Part],
    tracks: &[Track],
    t: f32,
    moved: &dyn Fn(&str) -> Option<Place>,
) -> Vec<Place> {
    let mut stands: Vec<Stand> = parts.iter().map(|p| p.rest).collect();
    for track in tracks {
        if let Some(s) = stands.get_mut(track.part) {
            track.put(s, t);
        }
    }
    let mut out: Vec<Place> = Vec::with_capacity(parts.len());
    for (p, s) in parts.iter().zip(&stands) {
        let mut own = s.place();
        if let Some(m) = moved(&p.name).filter(Place::sound) {
            own = own.after(&m);
        }
        let on = p.on.and_then(|i| out.get(i));
        out.push(on.map_or(own, |on| on.after(&own)));
    }
    out
}

// A body bent by its bones.
pub fn bent(mesh: &Mesh, joints: &[(usize, Place)], pull: &Pull, places: &[Place]) -> Mesh {
    let joints: Vec<Place> = joints
        .iter()
        .map(|(part, back)| places.get(*part).map_or(Place::STILL, |p| p.after(back)))
        .collect();
    let one = |i: usize| {
        let (which, share) = (pull.which[i], pull.share[i]);
        let mut m = Place([[0.0; 4]; 3]);
        for (j, k) in which.iter().zip(share).filter(|(_, k)| *k > 0.0) {
            let from = joints.get(*j as usize).unwrap_or(&Place::STILL);
            for (r, f) in m.0.iter_mut().flatten().zip(from.0.iter().flatten()) {
                *r += f * k;
            }
        }
        (m.put(mesh.points[i]), lean(&m.leaning(), mesh.normals[i]))
    };
    let (points, normals) = (0..mesh.points.len())
        .into_par_iter()
        .with_min_len(512)
        .map(one)
        .unzip();
    Mesh {
        points,
        normals,
        uv: mesh.uv.clone(),
        faces: mesh.faces.clone(),
        closed: mesh.closed,
    }
}

#[cfg(test)]
#[path = "pose_tests.rs"]
mod tests;
