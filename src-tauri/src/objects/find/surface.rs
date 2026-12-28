use crate::ai::director::eyes::Frame;
use crate::ai::screen::Screen;

// A picture of a recorded screen, red first, three bytes a point.
#[derive(Clone, Copy)]
pub struct Sight<'a> {
    pub px: &'a [u8],
    pub w: i32,
    pub h: i32,
}

// How far a side may lie from where the search in the small picture has put it.
const NEAR: i32 = 5;
// Two colours closer than this are the same surface.
const ALIKE: i32 = 14;
// A side is where the picture changes by this much on the whole.
const LEAST: i64 = 12;

fn apart(a: [i32; 3], b: [i32; 3]) -> i32 {
    (0..3).map(|i| (a[i] - b[i]).abs()).sum()
}

impl Sight<'_> {
    fn at(&self, x: i32, y: i32) -> [i32; 3] {
        let i = (y.clamp(0, self.h - 1) * self.w + x.clamp(0, self.w - 1)) as usize * 3;
        [0, 1, 2].map(|c| self.px[i + c] as i32)
    }

    fn frame(&self) -> Frame {
        let px = self.px.chunks_exact(3);
        Frame {
            w: self.w as u32,
            h: self.h as u32,
            px: px.flat_map(|p| [p[2], p[1], p[0], 255]).collect(),
        }
    }

    // The line across which the picture changes most, near `was`. `from` to `to` is the part of the side that is
    // looked at, away from its round corners.
    fn line(&self, was: i32, (from, to): (i32, i32), upright: bool) -> i32 {
        let inner = (to - from) / 5;
        let change = |p: i32| -> i64 {
            let one = |t: i32| match upright {
                true => apart(self.at(p - 1, t), self.at(p, t)),
                false => apart(self.at(t, p - 1), self.at(t, p)),
            };
            (from + inner..to - inner).map(|t| one(t) as i64).sum()
        };
        let near = (0..=NEAR).flat_map(|d| [was - d, was + d]);
        // Where there is no clear side, it stays where it was drawn.
        let mut best = (LEAST * (to - from - 2 * inner).max(1) as i64, was);
        for p in near {
            let v = change(p);
            if v > best.0 {
                best = (v, p);
            }
        }
        best.1
    }

    // left, top, right, bottom in points.
    fn sides(&self, [x, y, w, h]: [f32; 4]) -> [i32; 4] {
        let (fw, fh) = (self.w as f32, self.h as f32);
        [x * fw, y * fh, (x + w) * fw, (y + h) * fh].map(|v| v.round() as i32)
    }

    // The card, the button or the picture at a place, as shares of the picture.
    pub fn under(&self, [x, y]: [f32; 2]) -> Option<[f32; 4]> {
        let found = Screen::of(&self.frame(), &[]);
        let at = found.at(x, y)?.at;
        Some(self.exact([at.x, at.y, at.w, at.h]))
    }

    // The same box with its sides where the picture has them, when they are only a few points away.
    pub fn exact(&self, rect: [f32; 4]) -> [f32; 4] {
        let [l, t, r, b] = self.sides(rect);
        let (l, r) = (self.line(l, (t, b), true), self.line(r, (t, b), true));
        let (t, b) = (self.line(t, (l, r), false), self.line(b, (l, r), false));
        let (fw, fh) = (self.w as f32, self.h as f32);
        let (l, t, r, b) = (l as f32 / fw, t as f32 / fh, r as f32 / fw, b as f32 / fh);
        match r > l && b > t {
            true => [l, t, r - l, b - t],
            false => rect,
        }
    }

    // How round the corners of a box are, in points of a picture 1080 high.
    pub fn corners(&self, rect: [f32; 4]) -> f32 {
        let [l, t, r, b] = self.sides(rect);
        let most = ((r - l).min(b - t) / 2).max(1);
        let mut found = Vec::new();
        for (x, dx) in [(l, 1), (r - 1, -1)] {
            for (y, dy) in [(t, 1), (b - 1, -1)] {
                let outside = self.at(x - 2 * dx, y - 2 * dy);
                for down in 1..=3 {
                    let row = y + down * dy;
                    let inside = self.at(x + most * dx, row);
                    let clear = apart(inside, outside);
                    if clear < ALIKE * 2 {
                        continue;
                    }
                    let own = |i: i32| apart(self.at(x + i * dx, row), inside) * 2 < clear;
                    let across = (0..=most).find(|i| own(*i)).unwrap_or(most) as f32;
                    // The round corner that runs through a point so far across and so far down.
                    let down = down as f32 + 0.5;
                    let round = match across < 1.0 {
                        true => 0.0,
                        false => across + down + (2.0 * across * down).sqrt(),
                    };
                    found.push(round.min(most as f32));
                }
            }
        }
        if found.is_empty() {
            return 0.0;
        }
        found.sort_by(f32::total_cmp);
        (found[found.len() / 2] * 1080.0 / self.h as f32).round()
    }
}

#[cfg(test)]
#[path = "surface_tests.rs"]
mod tests;
