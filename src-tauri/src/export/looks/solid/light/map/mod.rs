mod spare;

use super::super::place::{cross, dot, unit, P3};
use super::super::scene::Mesh;
use super::tone::{exp2, log2};
use spare::{give, spare};

// The scene as one far lamp sees it: how much of each spot is covered, how deep it lies there and
// that depth squared, with smaller copies for wide shadows. One empty spot goes around each copy.
pub struct Map {
    axes: [P3; 3],
    from: [f32; 2],
    scale: f32,
    side: usize,
    first: f32,
    levels: Vec<Vec<[f32; 4]>>,
}

// Something that throws a shadow, with the places of its corners.
pub struct Caster<'a> {
    pub corners: Vec<P3>,
    pub mesh: &'a Mesh,
    pub alpha: f32,
    pub mirrored: bool,
}

// A shadow is never sharper than this, in spots of the map.
const SHARPEST: f32 = 2.2;

// How far around one looks for what stands close, and how much of the light that takes at the most.
const CLOSE: [(f32, f32); 3] = [(0.02, 0.45), (0.07, 0.45), (0.22, 0.4)];

impl Drop for Map {
    fn drop(&mut self) {
        self.levels.drain(..).for_each(give);
    }
}

impl Map {
    // `way` is where the light comes from.
    pub fn of(way: P3, side: usize, casters: &[Caster]) -> Map {
        let flat = if way[1].abs() < 0.9 {
            [0.0, 1.0, 0.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let u = unit(cross(flat, way));
        let axes = [u, cross(way, u), way];
        let mut spots: Vec<P3> = spare(0, [0.0; 3]);
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for c in casters.iter().flat_map(|c| &c.corners) {
            let p = axes.map(|a| dot(a, *c));
            for i in 0..3 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
            spots.push(p);
        }
        let wide = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(1e-6);
        let scale = (side as f32 - 4.0) / wide;
        let from = [0, 1].map(|i| (lo[i] + hi[i]) / 2.0 - side as f32 / 2.0 / scale);
        for p in &mut spots {
            *p = [(p[0] - from[0]) * scale, (p[1] - from[1]) * scale, -p[2]];
        }
        let mut near = spare(side * side, f32::MAX);
        let mut top = spare((side + 2) * (side + 2), [0.0f32; 4]);
        each(casters, &spots, true, side, |_, i, z| {
            near[i] = near[i].min(z)
        });
        for (y, row) in near.chunks_exact(side).enumerate() {
            let to = &mut top[(y + 1) * (side + 2) + 1..][..side];
            for (t, z) in to.iter_mut().zip(row).filter(|(_, z)| **z < f32::MAX) {
                *t = [1.0, *z, z * z, 0.0];
            }
        }
        each(casters, &spots, false, side, |alpha, i, z| {
            if z < near[i] {
                let t = &mut top[(i / side + 1) * (side + 2) + i % side + 1];
                let own = [1.0, z, z * z, 0.0];
                *t = [0, 1, 2, 3].map(|k| own[k] * alpha + t[k] * (1.0 - alpha));
            }
        });
        give(spots);
        give(near);
        let mut levels = vec![top];
        let mut s = side;
        while s > 4 {
            levels.push(half(&levels[levels.len() - 1], s));
            s /= 2;
        }
        Map {
            axes,
            from,
            scale,
            side,
            first: -hi[2],
            levels,
        }
    }

    fn one(&self, level: usize, x: f32, y: f32) -> [f32; 3] {
        let s = self.side >> level;
        let small = 1.0 / (1usize << level) as f32;
        let at = |v: f32| (v * small + 0.5).clamp(0.0, s as f32 + 0.999);
        let (x, y) = (at(x), at(y));
        let (i, j) = (x as usize, y as usize);
        let (fx, fy) = (x - i as f32, y - j as f32);
        let l = &self.levels[level];
        let row = j * (s + 2) + i;
        let (a, b) = (&l[row..row + 2], &l[row + s + 2..row + s + 4]);
        let k = [
            (1.0 - fx) * (1.0 - fy),
            fx * (1.0 - fy),
            (1.0 - fx) * fy,
            fx * fy,
        ];
        [0, 1, 2].map(|c| a[0][c] * k[0] + a[1][c] * k[1] + b[0][c] * k[2] + b[1][c] * k[3])
    }

    // What lies in a window `wide` spots wide around x, y.
    fn window(&self, wide: f32, x: f32, y: f32) -> [f32; 3] {
        let last = self.levels.len() - 1;
        let level = log2((wide * 0.5).max(1.0)).min(last as f32);
        let l = (level as usize).min(last.saturating_sub(1));
        let t = level - l as f32;
        let (a, b) = (self.one(l, x, y), self.one((l + 1).min(last), x, y));
        [0, 1, 2].map(|c| a[c] + (b[c] - a[c]) * t)
    }

    // How much of what lies around a point is covered by things that are close before it, looked at from near by and
    // from further away.
    pub fn close(&self, p: P3) -> f32 {
        let [x, y, deep] = self.axes.map(|a| dot(a, p));
        let (x, y) = (
            (x - self.from[0]) * self.scale,
            (y - self.from[1]) * self.scale,
        );
        let open = CLOSE.map(|(wide, much)| {
            let [cover, one, _] = self.window((wide * self.scale).max(SHARPEST), x, y);
            let gap = (one / cover.max(1e-4) + deep).max(0.0);
            1.0 - cover * much * exp2(-2.0 * gap / wide)
        });
        1.0 - open.iter().product::<f32>()
    }

    // How much of the lamp a point sees, from 0 to 1. `spread` is how wide the lamp is, as a share
    // of its distance: far from what stands in the light the shadow gets that much wider.
    pub fn seen(&self, p: P3, n: P3, spread: f32) -> f32 {
        let facing = dot(n, self.axes[2]);
        let off = 1.6 / self.scale;
        let p = [0, 1, 2].map(|i| p[i] + n[i] * off);
        let [x, y, deep] = self.axes.map(|a| dot(a, p));
        let (x, y) = (
            (x - self.from[0]) * self.scale,
            (y - self.from[1]) * self.scale,
        );
        let deep = -deep;
        let far = deep - self.first;
        if far <= 0.0 {
            return 1.0;
        }
        let widest = self.side as f32 * 0.5;
        let grow = spread * self.scale;
        let first = (far * grow).min(widest).max(SHARPEST);
        let (_, gap) = share(self.window(first, x, y), deep);
        if gap <= 0.0 {
            return 1.0;
        }
        let wide = (gap.min(far) * grow).min(first).max(SHARPEST);
        let slope = ((1.0 - facing * facing).max(0.0).sqrt() / facing.max(0.12)).min(6.0);
        let nearer = deep - wide * 0.22 * slope / self.scale;
        share(self.window(wide, x, y), nearer).0
    }
}

// How much of a window lies behind `deep` or is empty, and how far away what stands before it is.
fn share([cover, one, two]: [f32; 3], deep: f32) -> (f32, f32) {
    if cover < 1e-4 {
        return (1.0, 0.0);
    }
    // Around `deep`, so that the numbers stay small.
    let mid = one - cover * deep;
    let square = two - 2.0 * deep * one + cover * deep * deep;
    if mid >= 0.0 {
        return (1.0, 0.0);
    }
    let spread = (square - mid * mid).max(1e-7);
    (spread / (spread + mid * mid), -mid + spread / -mid)
}

fn half(from: &[[f32; 4]], s: usize) -> Vec<[f32; 4]> {
    let n = s / 2;
    let mut out = spare((n + 2) * (n + 2), [0.0; 4]);
    for y in 0..n {
        let above = &from[(y * 2 + 1) * (s + 2) + 1..][..s];
        let below = &from[(y * 2 + 2) * (s + 2) + 1..][..s];
        let row = &mut out[(y + 1) * (n + 2) + 1..][..n];
        for ((t, a), b) in row
            .iter_mut()
            .zip(above.chunks_exact(2))
            .zip(below.chunks_exact(2))
        {
            *t = [0, 1, 2, 3].map(|c| (a[0][c] + a[1][c] + b[0][c] + b[1][c]) * 0.25);
        }
    }
    out
}

// Calls `on` with the opacity, the spot and the depth for every face that is solid, or for all
// others.
fn each(
    all: &[Caster],
    spots: &[P3],
    solid: bool,
    side: usize,
    mut on: impl FnMut(f32, usize, f32),
) {
    let mut from = 0;
    for c in all {
        let own = &spots[from..from + c.corners.len()];
        from += c.corners.len();
        if (c.alpha > 0.995) != solid {
            continue;
        }
        // Of a closed solid body only what looks towards the lamp can be the nearest.
        let front = match (solid && c.mesh.closed, c.mirrored) {
            (true, false) => 1.0,
            (true, true) => -1.0,
            _ => 0.0,
        };
        for f in &c.mesh.faces {
            lay(f.map(|i| own[i as usize]), front, side, |i, z| {
                on(c.alpha, i, z)
            });
        }
    }
}

// Every spot of the map whose middle lies in the face, with its depth there.
fn lay([a, b, c]: [P3; 3], front: f32, side: usize, mut on: impl FnMut(usize, f32)) {
    let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    if area.abs() < 1e-9 || area * front < 0.0 {
        return;
    }
    let ends = |i: usize| {
        let (lo, hi) = (a[i].min(b[i]).min(c[i]), a[i].max(b[i]).max(c[i]));
        // Below zero a number is cut to zero, and no face is larger than the map.
        ((lo + 0.5) as usize, ((hi + 0.5) as usize).min(side))
    };
    let ((x0, x1), (y0, y1)) = (ends(0), ends(1));
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let k = 1.0 / area;
    let of = |p: P3, q: P3| {
        [
            (p[1] - q[1]) * k,
            (q[0] - p[0]) * k,
            (p[0] * q[1] - p[1] * q[0]) * k,
        ]
    };
    let e = [of(b, c), of(c, a), of(a, b)];
    let deep = [a[2], b[2], c[2]];
    let small = -1e-4;
    for y in y0..y1 {
        for x in x0..x1 {
            let w = e.map(|e| e[0] * (x as f32 + 0.5) + e[1] * (y as f32 + 0.5) + e[2]);
            if w[0] >= small && w[1] >= small && w[2] >= small {
                on(
                    y * side + x,
                    w[0] * deep[0] + w[1] * deep[1] + w[2] * deep[2],
                );
            }
        }
    }
}
