use crate::ai::director::eyes::Frame;
use crate::ai::screen::{Screen, Sort};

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

// A page has at least so many surfaces, and this much of it has one plain colour. Photos have next to nothing of that.
const PAGE: usize = 5;
const PLAIN: f32 = 0.3;
// So many times wider than high is a bar, not a card.
const BAR: f32 = 8.0;
// Shares of the picture this close are the same.
const SAME: f32 = 0.004;

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < SAME
}

// Whether there is another one like it above or below: the row of a list is a thing of its own.
fn is_row(all: &[[f32; 4]], [x, y, w, h]: [f32; 4]) -> bool {
    let like = |o: &[f32; 4]| near(o[0], x) && near(o[2], w) && near(o[3], h) && !near(o[1], y);
    all.iter().any(like)
}

// The smallest of the surfaces at a place. The head or the foot of a card is the card, but the page is nobody's card.
fn under(all: &[[f32; 4]], [x, y]: [f32; 2]) -> Option<[f32; 4]> {
    const WHOLE: f32 = 0.6;
    let has = |[l, t, w, h]: &[f32; 4]| (*l..=l + w).contains(&x) && (*t..=t + h).contains(&y);
    let mut here: Vec<_> = all
        .iter()
        .filter(|a| has(a) && a[2] * a[3] < WHOLE)
        .collect();
    here.sort_by(|a, b| (a[2] * a[3]).total_cmp(&(b[2] * b[3])));
    let mut here = here.into_iter().copied();
    let mut got = here.next()?;
    for o in here {
        let same = near(o[0], got[0]) && near(o[2], got[2]);
        let end = near(o[1], got[1]) || near(o[1] + o[3], got[1] + got[3]);
        if same && end && !is_row(all, got) {
            got = o;
        }
    }
    Some(got)
}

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

    // Every card, button and picture on it, with exact sides.
    fn surfaces(&self) -> Vec<[f32; 4]> {
        let found = Screen::of(&self.frame(), &[]).things.into_iter();
        let found = found.filter(|t| t.sort != Sort::Words).map(|t| t.at);
        found.map(|a| self.exact([a.x, a.y, a.w, a.h])).collect()
    }

    // How much of it has the same colour as what is around it.
    fn plain(&self) -> f32 {
        const ACROSS: i32 = 320;
        let step = (self.w / ACROSS).max(1);
        let near = (step / 2).max(1);
        let same = |x: i32, y: i32| {
            let own = self.at(x, y);
            let to = [(near, 0), (0, near), (-near, 0)];
            to.map(|(a, b)| apart(own, self.at(x + a, y + b)))
                .iter()
                .sum::<i32>()
                <= 3
        };
        let some = |n: i32| (step..n - step).step_by(step as usize);
        let all = some(self.h).flat_map(|y| some(self.w).map(move |x| (x, y)));
        let (on, of) = all.fold((0, 0), |(on, of), (x, y)| (on + same(x, y) as i32, of + 1));
        on as f32 / of.max(1) as f32
    }

    // The surfaces of a page or a program. None for a photo or a film.
    fn page(&self) -> Option<Vec<[f32; 4]>> {
        if self.plain() < PLAIN {
            return None;
        }
        Some(self.surfaces()).filter(|all| all.len() >= PAGE)
    }

    pub fn is_page(&self) -> bool {
        self.page().is_some()
    }

    // The card, the button or the picture at a place, as shares of the picture.
    pub fn under(&self, at: [f32; 2]) -> Option<[f32; 4]> {
        under(&self.surfaces(), at)
    }

    // The same for a page only, and without a bar that stands alone: that is the head of a window whose body has no
    // clear edge.
    pub fn on_page(&self, at: [f32; 2]) -> Option<[f32; 4]> {
        let all = self.page()?;
        let got = under(&all, at)?;
        (!self.is_bar(got) || is_row(&all, got)).then(|| self.with_head(&all, got))
    }

    fn is_bar(&self, [_, _, w, h]: [f32; 4]) -> bool {
        w * self.w as f32 > h * self.h as f32 * BAR
    }

    // A window with the bar that lies on top of it. One from side to side is the head of the page.
    fn with_head(&self, all: &[[f32; 4]], [x, y, w, h]: [f32; 4]) -> [f32; 4] {
        const SIDE_TO_SIDE: f32 = 0.95;
        let on_top = |o: &&[f32; 4]| near(o[0], x) && near(o[2], w) && near(o[1] + o[3], y);
        match all.iter().filter(on_top).find(|o| self.is_bar(**o)) {
            Some(o) if w < SIDE_TO_SIDE => [x, o[1], w, y + h - o[1]],
            _ => [x, y, w, h],
        }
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
