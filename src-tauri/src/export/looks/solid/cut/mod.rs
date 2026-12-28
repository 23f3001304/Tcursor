mod fill;

use super::last::{Last, Same};
use super::place::{by, cross, dot, long, mix, unit, P3};
use super::scene::Mesh;
use fill::{fill, Side, P2};
use std::sync::Arc;

// What lies further in `way` than `at` is taken away.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane {
    pub way: P3,
    pub at: f32,
}

impl Plane {
    fn over(&self, p: P3) -> f32 {
        dot(self.way, p) - self.at
    }

    // Two ways that lie in it, so that both and its own go against the clock.
    fn axes(&self) -> [P3; 2] {
        let flat = if self.way[1].abs() < 0.9 * long(self.way) {
            [0.0, 1.0, 0.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let u = unit(cross(flat, self.way));
        [u, unit(cross(self.way, u))]
    }
}

// What a cut leaves of a body, and the faces that it opens.
#[derive(Clone, Debug)]
pub struct Cut {
    pub rest: Arc<Mesh>,
    pub open: Option<Arc<Mesh>>,
}

#[derive(Clone, Copy)]
struct Corner {
    at: P3,
    normal: P3,
    uv: [f32; 2],
}

// INVARIANT: an edge is cut at the same point from both of its sides, or light would fall through.
fn between(a: &Corner, b: &Corner, p: &Plane) -> Corner {
    let (a, b) = if b.at < a.at { (b, a) } else { (a, b) };
    let (da, db) = (p.over(a.at), p.over(b.at));
    let t = da / (da - db);
    let uv = [0, 1].map(|i| a.uv[i] + (b.uv[i] - a.uv[i]) * t);
    Corner {
        at: mix(a.at, b.at, t),
        normal: mix(a.normal, b.normal, t),
        uv,
    }
}

// A face without corners in it, in what is taken away by a plane and what is left.
fn parted(face: &[Corner], p: &Plane) -> [Vec<Corner>; 2] {
    let mut out = [Vec::new(), Vec::new()];
    for (i, a) in face.iter().enumerate() {
        let b = &face[(i + 1) % face.len()];
        let (over, next) = (p.over(a.at) > 0.0, p.over(b.at) > 0.0);
        out[!over as usize].push(*a);
        if over != next {
            let c = between(a, b, p);
            out.iter_mut().for_each(|o| o.push(c));
        }
    }
    out
}

struct Rest {
    mesh: Mesh,
    // Where a corner of the whole body is now.
    known: Vec<u32>,
}

impl Rest {
    fn keep(&mut self, from: &Mesh, i: u32) -> u32 {
        let known = &mut self.known[i as usize];
        if *known == u32::MAX {
            *known = self.mesh.points.len() as u32;
            self.mesh.points.push(from.points[i as usize]);
            self.mesh.normals.push(from.normals[i as usize]);
            self.mesh.uv.extend(from.uv.get(i as usize));
        }
        *known
    }

    fn add(&mut self, face: &[Corner], uv: bool) {
        let from = self.mesh.points.len() as u32;
        for c in face {
            self.mesh.points.push(c.at);
            self.mesh.normals.push(unit(c.normal));
            if uv {
                self.mesh.uv.push(c.uv);
            }
        }
        let fan = 2..face.len() as u32;
        self.mesh
            .faces
            .extend(fan.map(|k| [from, from + k - 1, from + k]));
    }
}

fn rest(m: &Mesh, planes: &[Plane]) -> Mesh {
    let mut out = Rest {
        mesh: Mesh::default(),
        known: vec![u32::MAX; m.points.len()],
    };
    let over: Vec<u8> = m
        .points
        .iter()
        .map(|p| (0..planes.len()).fold(0, |a, i| a | ((planes[i].over(*p) > 0.0) as u8) << i))
        .collect();
    let all = (1u8 << planes.len()) - 1;
    for f in &m.faces {
        let of = f.map(|i| over[i as usize]);
        if of[0] | of[1] | of[2] != all {
            // It lies on the side that stays of at least one plane.
            let face = f.map(|i| out.keep(m, i));
            out.mesh.faces.push(face);
            continue;
        }
        if of[0] & of[1] & of[2] == all {
            continue;
        }
        let mut left: Vec<Corner> = f
            .iter()
            .map(|i| Corner {
                at: m.points[*i as usize],
                normal: m.normals[*i as usize],
                uv: m.uv.get(*i as usize).copied().unwrap_or_default(),
            })
            .collect();
        for p in planes {
            let [over, stays] = parted(&left, p);
            out.add(&stays, !m.uv.is_empty());
            left = over;
        }
    }
    out.mesh
}

// The lines in which a body meets a plane, with the body to their left.
fn sides(m: &Mesh, p: &Plane, [u, v]: [P3; 2]) -> Vec<Side> {
    let over: Vec<bool> = m.points.iter().map(|q| p.over(*q) > 0.0).collect();
    let corner = |i: u32| Corner {
        at: m.points[i as usize],
        normal: [0.0; 3],
        uv: [0.0; 2],
    };
    let mut out = vec![];
    for f in &m.faces {
        let (mut from, mut to) = (None, None);
        for (a, b) in [(f[0], f[1]), (f[1], f[2]), (f[2], f[0])] {
            let at = || {
                let q = between(&corner(a), &corner(b), p).at;
                [dot(q, u), dot(q, v)]
            };
            match (over[a as usize], over[b as usize]) {
                (true, false) => from = Some(at()),
                (false, true) => to = Some(at()),
                _ => {}
            }
        }
        if let (Some(a), Some(b)) = (from, to) {
            out.push([a, b]);
        }
    }
    out
}

fn open(m: &Mesh, planes: &[Plane]) -> Mesh {
    let mut out = Mesh::default();
    for (i, p) in planes.iter().enumerate() {
        let [u, v] = p.axes();
        let far = by(p.way, p.at / dot(p.way, p.way));
        let normal = unit(p.way);
        for face in fill(&sides(m, p, [u, v])) {
            let corner = |q: &P2| Corner {
                at: [0, 1, 2].map(|k| far[k] + u[k] * q[0] + v[k] * q[1]),
                normal,
                uv: [0.0; 2],
            };
            let mut left: Vec<Corner> = face.iter().map(corner).collect();
            for (_, o) in planes.iter().enumerate().filter(|(j, _)| *j != i) {
                [left, _] = parted(&left, o);
            }
            let from = out.points.len() as u32;
            let fan = 2..left.len() as u32;
            out.faces
                .extend(fan.map(|k| [from, from + k - 1, from + k]));
            out.points.extend(left.iter().map(|c| c.at));
            out.normals.extend(left.iter().map(|_| normal));
        }
    }
    out
}

// A body without what lies over all the planes at once: one plane takes a side away, two a corner. The same cut
// is not made twice.
pub fn cut(mesh: &Arc<Mesh>, planes: &[Plane]) -> Cut {
    static KEPT: Last<(Same, Vec<Plane>), Cut> = Last::new(96);
    let key = (Same(mesh.clone()), planes.to_vec());
    KEPT.of(key, |(m, planes)| made(&m.0, planes))
}

fn made(m: &Arc<Mesh>, planes: &[Plane]) -> Cut {
    let whole = |rest| Cut { rest, open: None };
    let over = |p: &Plane| {
        let all = m.points.iter().map(|q| p.over(*q) > 0.0);
        all.fold((false, true), |(any, all), o| (any || o, all && o))
    };
    let ends: Vec<(bool, bool)> = planes.iter().map(over).collect();
    if planes.is_empty() || ends.iter().any(|(any, _)| !any) {
        return whole(m.clone());
    }
    if ends.iter().all(|(_, all)| *all) {
        return whole(Arc::default());
    }
    let open = Some(open(m, planes)).filter(|o| m.closed && !o.faces.is_empty());
    Cut {
        rest: Arc::new(rest(m, planes)),
        open: open.map(Arc::new),
    }
}

#[cfg(test)]
#[path = "cut_tests.rs"]
mod tests;
