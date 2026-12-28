use super::super::super::place::{by, cross, dot, sub, unit, P3};
use super::{Corner, Spot, View, NEAREST};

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
    // The most that this can be.
    pub bulge: f32,
    // How much its normals turn from one pixel to the next, squared.
    pub bend: f32,
    // The way it really looks, towards the eye.
    pub way: P3,
}

impl Face {
    // How deep it is there, as if it went on without end.
    pub fn middle(&self, [x, y]: [f32; 2]) -> f32 {
        self.deep[0] * x + self.deep[1] * y + self.deep[2]
    }
}

// The least height of a face, in parts of its longest side.
const THIN: f32 = 1e-6;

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

// The sides of a face around its corners, larger inside, and how it gets deeper. None when it has no size.
pub fn plane(s: [Spot; 3]) -> Option<([[f32; 3]; 3], [f32; 3], f32)> {
    let area = (s[1].x - s[0].x) * (s[2].y - s[0].y) - (s[1].y - s[0].y) * (s[2].x - s[0].x);
    // Of a face thinner than this only the rounding of its numbers would be seen.
    let long = [(0, 1), (1, 2), (2, 0)].map(|(a, b)| {
        let (x, y) = (s[a].x - s[b].x, s[a].y - s[b].y);
        x * x + y * y
    });
    let least = (THIN * long[0].max(long[1]).max(long[2])).max(1e-7);
    if !area.is_finite() || area.abs() < least {
        return None;
    }
    let flip = if area < 0.0 { -1.0 } else { 1.0 };
    let sides = [(1, 2), (2, 0), (0, 1)].map(|(a, b)| side(s[a], s[b]).map(|v| v * flip));
    let deep = [0, 1, 2].map(|k| (0..3).map(|i| sides[i][k] * s[i].deep).sum::<f32>() / area.abs());
    Some((sides, deep, area))
}

// `front` is the sign of the outside, 0 to see both sides.
pub fn face(corners: [u32; 3], c: [&Corner; 3], front: f32) -> Option<Face> {
    let s = c.map(|c| c.spot);
    let (sides, deep, area) = plane(s).filter(|(_, _, area)| area * front <= 0.0)?;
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
    let round = [(1, 2), (2, 0), (0, 1)].map(|(a, b)| rise(c[a], c[b]) + rise(c[b], c[a]));
    let bulge = round.iter().map(|r| r.abs()).sum::<f32>() * 0.25;
    let round = round.map(|r| r / (area * area));
    Some(Face {
        corners,
        sides,
        deep,
        depths: [d0, d1],
        room: [x0, y0, x1, y1],
        round,
        bulge,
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
pub fn cut(c: [&Corner; 3], v: &View) -> Vec<Corner> {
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
