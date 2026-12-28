use super::sheet::{crop, scaled};
use super::Frame;
use crate::export::preview::jpeg_encode;
use crate::objects::find::Glimpse;

const WIDE: u32 = 960;
// How much of everything else is left.
const DARK: f32 = 0.3;
const LINE: [f32; 3] = [40.0, 190.0, 255.0];
// A small object is shown from so near that it takes this much of the picture.
const LARGE: f32 = 0.45;

// left, top, right, bottom of everything there is, in points.
fn around(shape: &[u8], w: usize) -> Option<[usize; 4]> {
    let on = || {
        shape
            .iter()
            .enumerate()
            .filter(|(_, v)| **v > 127)
            .map(|(i, _)| (i % w, i / w))
    };
    let (l, r) = (on().map(|p| p.0).min()?, on().map(|p| p.0).max()?);
    let (t, b) = (on().map(|p| p.1).min()?, on().map(|p| p.1).max()?);
    Some([l, t, r + 1, b + 1])
}

// The part of the picture to show: all of it, or a smaller one of the same shape around the object.
fn part(shape: &[u8], (w, h): (usize, usize)) -> [f32; 4] {
    let Some([l, t, r, b]) = around(shape, w) else {
        return [0.0, 0.0, 1.0, 1.0];
    };
    let of = |v: usize, n: usize| v as f32 / n as f32;
    let side = of(r - l, w).max(of(b - t, h)) / LARGE;
    let side = side.clamp(0.12, 1.0);
    let from = |lo: f32, hi: f32| ((lo + hi - side) / 2.0).clamp(0.0, 1.0 - side);
    [
        from(of(l, w), of(r, w)),
        from(of(t, h), of(b, h)),
        side,
        side,
    ]
}

// A picture in which the object stands out: everything else is dark, and a line runs around it. With the part of the
// recording it shows.
pub fn lit(g: &Glimpse) -> Result<(Vec<u8>, [f32; 4]), String> {
    let (w, h) = (g.size.0 as usize, g.size.1 as usize);
    let part = part(&g.shape, (w, h));
    let r = ((w as f32 * part[2] / 480.0).round() as i32).max(1);
    let on = |x: i32, y: i32| {
        let there = x >= 0 && y >= 0 && x < w as i32 && y < h as i32;
        there && g.shape[y as usize * w + x as usize] > 127
    };
    let near = |x: i32, y: i32| {
        [(r, 0), (-r, 0), (0, r), (0, -r)]
            .iter()
            .any(|(a, b)| on(x + a, y + b))
    };
    let one = |i: usize| {
        let (x, y) = ((i % w) as i32, (i / w) as i32);
        let own = g.shape[i] as f32 / 255.0;
        let light = DARK + (1.0 - DARK) * own;
        let edge = !on(x, y) && near(x, y);
        let of = |c: usize| match edge {
            true => LINE[c],
            false => g.rgb[i * 3 + 2 - c] as f32 * light,
        };
        [of(0) as u8, of(1) as u8, of(2) as u8, 255]
    };
    let all = Frame {
        w: g.size.0,
        h: g.size.1,
        px: (0..w * h).flat_map(one).collect(),
    };
    let cut = crop(&all, part);
    let k = WIDE as f32 / cut.w.max(cut.h) as f32;
    let to = |v: u32| ((v as f32 * k).round() as u32).max(1);
    let (tw, th) = (to(cut.w), to(cut.h));
    let small = scaled(cut, tw, th)?;
    let jpeg = jpeg_encode(&small.px, tw, th).map_err(|e| e.to_string())?;
    Ok((jpeg, part))
}

#[cfg(test)]
#[path = "lit_tests.rs"]
mod tests;
