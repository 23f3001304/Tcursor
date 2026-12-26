use crate::export::cursor::draw::sprite::{Art, CursorSprite};
use rayon::prelude::*;
use std::sync::Arc;

pub type Clip = (i32, i32, i32, i32);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stamp {
    pub at: (f32, f32),
    pub scale: (f32, f32),
    pub angle_deg: f32,
    pub alpha: f32,
}

struct Print {
    art: Arc<Art>,
    hot: (f32, f32),
    s: Stamp,
    clip: Clip,
}

impl PartialEq for Print {
    fn eq(&self, o: &Self) -> bool {
        Arc::ptr_eq(&self.art, &o.art) && (self.hot, self.s, self.clip) == (o.hot, o.s, o.clip)
    }
}

// What to stamp on one frame. Two equal ones paint the same pixels, so a resting pointer is drawn
// (and sent to the graphics card) once.
#[derive(PartialEq, Default)]
pub struct Canvas {
    pub w: u32,
    pub h: u32,
    prints: Vec<Print>,
}

impl Canvas {
    pub fn new(w: u32, h: u32) -> Self {
        Self {
            w,
            h,
            prints: Vec::new(),
        }
    }

    // The sprite with its hotspot on `s.at`, at any fraction of a pixel.
    pub fn stamp(&mut self, spr: &CursorSprite, s: Stamp, clip: Clip) {
        let ok = s.scale.0 > 0.0 && s.scale.1 > 0.0 && s.alpha > 0.002 && spr.w > 0 && spr.h > 0;
        if ok && s.at.0.is_finite() && s.at.1.is_finite() {
            self.prints.push(Print {
                art: spr.art.clone(),
                hot: (spr.hot.0 * spr.w as f32, spr.hot.1 * spr.h as f32),
                s,
                clip,
            });
        }
    }

    pub fn paint(&self, px: &mut [u8]) -> Option<[u32; 4]> {
        let on = |p| Print::reach(p, self.w, self.h).map(|b| (p, b));
        let spots: Vec<(&Print, [u32; 4])> = self.prints.iter().filter_map(on).collect();
        let whole = spots.iter().map(|s| s.1).reduce(|a, b| {
            [
                a[0].min(b[0]),
                a[1].min(b[1]),
                a[2].max(b[2]),
                a[3].max(b[3]),
            ]
        })?;
        let row = self.w as usize * 4;
        let lines = &mut px[whole[1] as usize * row..whole[3] as usize * row];
        lines.par_chunks_mut(row).enumerate().for_each(|(i, line)| {
            let y = whole[1] + i as u32;
            for (p, b) in &spots {
                if (b[1]..b[3]).contains(&y) {
                    p.row(line, y, (b[0], b[2]));
                }
            }
        });
        Some(whole)
    }
}

impl Print {
    fn row(&self, line: &mut [u8], y: u32, (x0, x1): (u32, u32)) {
        let Stamp { at, scale, .. } = self.s;
        let (sin, cos) = self.s.angle_deg.to_radians().sin_cos();
        let foot = (1.0 / scale.0, 1.0 / scale.1);
        let alpha = self.s.alpha.min(1.0);
        let dy = y as f32 + 0.5 - at.1;
        for (x, d) in (x0..x1).zip(line[x0 as usize * 4..].chunks_exact_mut(4)) {
            let dx = x as f32 + 0.5 - at.0;
            let (ux, uy) = (dx * cos + dy * sin, dy * cos - dx * sin);
            let on = (self.hot.0 + ux * foot.0, self.hot.1 + uy * foot.1);
            let p = self.art.sample(on, foot);
            let a = p[3] * alpha;
            if a <= 0.002 {
                continue;
            }
            for c in 0..3 {
                d[c] = (d[c] as f32 * (1.0 - a) + p[c] * alpha + 0.5) as u8;
            }
            d[3] = (d[3] as f32 * (1.0 - a) + 255.0 * a + 0.5) as u8;
        }
    }

    // The part of the frame it can touch.
    fn reach(&self, w: u32, h: u32) -> Option<[u32; 4]> {
        let (sin, cos) = self.s.angle_deg.to_radians().sin_cos();
        let ([ix0, iy0, ix1, iy1], s, clip) = (self.art.ink, &self.s, self.clip);
        let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
        for (cx, cy) in [(ix0, iy0), (ix1, iy0), (ix1, iy1), (ix0, iy1)] {
            let (vx, vy) = ((cx - self.hot.0) * s.scale.0, (cy - self.hot.1) * s.scale.1);
            let p = (s.at.0 + vx * cos - vy * sin, s.at.1 + vx * sin + vy * cos);
            lo = (lo.0.min(p.0), lo.1.min(p.1));
            hi = (hi.0.max(p.0), hi.1.max(p.1));
        }
        let x0 = ((lo.0 - 1.0).floor() as i32).max(0).max(clip.0);
        let y0 = ((lo.1 - 1.0).floor() as i32).max(0).max(clip.1);
        let x1 = ((hi.0 + 1.0).ceil() as i32).min(w as i32).min(clip.2);
        let y1 = ((hi.1 + 1.0).ceil() as i32).min(h as i32).min(clip.3);
        (x0 < x1 && y0 < y1).then_some([x0 as u32, y0 as u32, x1 as u32, y1 as u32])
    }
}

#[cfg(test)]
#[path = "stamp_tests.rs"]
mod tests;
