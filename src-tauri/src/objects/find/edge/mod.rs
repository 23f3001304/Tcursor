mod rays;
pub(super) mod sums;

use rays::{worked_out, Side};
use sums::{along, mean};

pub type Plane = Vec<f32>;

// What a model answers: how much of the object there is, from 0 to 255, on a sheet that is usually much coarser
// than the picture and always covers all of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Mask {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

// The part of the picture that is worked on.
struct Room {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
}

impl Mask {
    fn at(&self, x: f32, y: f32) -> f32 {
        let on = |v: f32, n: usize| {
            let v = (v * n as f32 - 0.5).clamp(0.0, (n - 1) as f32);
            (v as usize, (v as usize + 1).min(n - 1), v.fract())
        };
        let ((x0, x1, fx), (y0, y1, fy)) = (on(x, self.w), on(y, self.h));
        let px = |x: usize, y: usize| self.px[y * self.w + x] as f32 / 255.0;
        let row = |y: usize| px(x0, y) * (1.0 - fx) + px(x1, y) * fx;
        row(y0) * (1.0 - fy) + row(y1) * fy
    }

    // Everything of the object and a little around it, on a picture of this size.
    fn room(&self, (w, h): (usize, usize), around: usize) -> Option<Room> {
        const FEW: u8 = 10;
        let rows = || self.px.chunks_exact(self.w);
        let some = |r: &[u8]| r.iter().any(|v| *v > FEW);
        let (top, end) = (rows().position(some)?, rows().rposition(some)? + 1);
        let left = rows().filter_map(|r| r.iter().position(|v| *v > FEW));
        let right = rows().filter_map(|r| r.iter().rposition(|v| *v > FEW));
        let (left, right) = (left.min()?, right.max()? + 1);
        let from = |v: usize, n: usize, all: usize| (v * all / n).saturating_sub(around);
        let to = |v: usize, n: usize, all: usize| (v * all).div_ceil(n).saturating_add(around);
        let (x, y) = (from(left, self.w, w), from(top, self.h, h));
        let (x1, y1) = (to(right, self.w, w).min(w), to(end, self.h, h).min(h));
        Some(Room {
            x,
            y,
            w: x1 - x,
            h: y1 - y,
        })
    }
}

fn sides(v: &[f32], inside: f32, outside: f32) -> Vec<Side> {
    let side = |v: &f32| match *v {
        v if v >= inside => Side::In,
        v if v <= outside => Side::Out,
        _ => Side::Open,
    };
    v.iter().map(side).collect()
}

// The shape at the size of the picture. A mask that is almost as fine already only gets its size.
pub fn whole(rgb: &[u8], size: (usize, usize), mask: &Mask) -> Vec<u8> {
    const FINE: f32 = 1.6;
    let (w, h) = size;
    let cell = (w as f32 / mask.w as f32).max(h as f32 / mask.h as f32);
    if cell > FINE {
        return refined(rgb, size, mask);
    }
    let at = |i: usize| {
        let on = |v: usize, all: usize| (v as f32 + 0.5) / all as f32;
        (mask.at(on(i % w, w), on(i / w, h)) * 255.0).round() as u8
    };
    (0..w * h).map(at).collect()
}

// Brings a coarse mask to the edges of the picture it was made from. Near the edge of the mask every point is
// worked out again from its colour and the colours on both sides, so that single hairs come back and nothing of
// what is behind stays with the object.
fn refined(rgb: &[u8], (w, h): (usize, usize), mask: &Mask) -> Vec<u8> {
    let mut out = vec![0; w * h];
    let cell = (w as f32 / mask.w as f32)
        .max(h as f32 / mask.h as f32)
        .max(1.0);
    let wide = (cell * 2.0).round() as usize;
    let Some(room) = mask.room((w, h), wide * 3) else {
        return out;
    };
    let places = || (0..room.h).flat_map(|y| (0..room.w).map(move |x| (x, y)));
    let said: Plane = places()
        .map(|(x, y)| {
            let on = |v: usize, all: usize| (v as f32 + 0.5) / all as f32;
            mask.at(on(room.x + x, w), on(room.y + y, h))
        })
        .collect();
    let said = mean(&said, room.w, (cell * 0.6) as usize);
    let plane = |c: usize| -> Plane {
        let at = |(x, y): (usize, usize)| ((room.y + y) * w + room.x + x) * 3 + c;
        places().map(|p| rgb[at(p)] as f32 / 255.0).collect()
    };
    let pic = [plane(0), plane(1), plane(2)];
    let calm = [0, 1, 2].map(|c| mean(&pic[c], room.w, 1));
    // Open is everything near the edge, but colours are taken from much nearer to it.
    let half: Plane = said.iter().map(|v| (*v > 0.5) as u8 as f32).collect();
    let near = mean(&mean(&half, room.w, wide), room.w, (wide / 2).max(1));
    let open = sides(&near, 0.985, 0.015);
    let step = (cell * 0.7) as usize;
    let sure: Plane = said.iter().map(|v| (*v > 0.85) as u8 as f32).collect();
    let gone: Plane = said.iter().map(|v| (*v < 0.08) as u8 as f32).collect();
    let (sure, gone) = (mean(&sure, room.w, step), mean(&gone, room.w, step));
    let known: Plane = sure
        .iter()
        .zip(&gone)
        .map(|(a, b)| 0.5 + (a - b) / 2.0)
        .collect();
    let known = sides(&known, 0.999, 0.001);
    let found = worked_out(&pic, &calm, &open, &known, &said, room.w, wide * 5);
    let even = along(&pic, &found, room.w, 2);
    for (i, (x, y)) in places().enumerate() {
        let v = match open[i] {
            Side::Open => ((even[i] - 0.04) / 0.92).clamp(0.0, 1.0),
            Side::In => 1.0,
            Side::Out => 0.0,
        };
        out[(room.y + y) * w + room.x + x] = (v * 255.0).round() as u8;
    }
    out
}

#[cfg(test)]
#[path = "edge_tests.rs"]
mod tests;
