mod boxed;
mod marks;

pub use boxed::Boxed;
pub use marks::Grey;
use marks::{places, Area, Marks, Way};

// Follows a box of a recorded screen by comparing pictures. A page scrolls and a window is dragged by whole points,
// so the box is found again exactly, or it has not moved.
pub struct Follower {
    size: Way,
    at: Way,
    // How it looked when it was found, and how it looked last.
    first: Marks,
    last: Marks,
    // The picture before, to see by how much its surroundings move while the box itself is out of the picture.
    was: Vec<u8>,
    gone: bool,
}

// Most of it has to be in the picture to be found by itself.
const LEAST: f32 = 0.45;

fn shown((x, y): Way, (w, h): Way, pic: Grey) -> f32 {
    let across = (x + w).min(pic.w) - x.max(0);
    let down = (y + h).min(pic.h) - y.max(0);
    across.max(0) as f32 * down.max(0) as f32 / (w as f32 * h as f32).max(1.0)
}

impl Follower {
    pub fn new(pic: Grey, rect: [f32; 4]) -> Follower {
        let on = |v: f32, n: i32| (v * n as f32).round() as i32;
        let at = (on(rect[0], pic.w), on(rect[1], pic.h));
        let size = (on(rect[2], pic.w).max(1), on(rect[3], pic.h).max(1));
        let first = Marks::of(pic, [at.0, at.1, size.0, size.1], |_, _| true);
        Follower {
            size,
            at,
            last: first.clone(),
            first,
            was: pic.px.to_vec(),
            gone: false,
        }
    }

    // Where the box is in the next picture, in points: its left upper corner. None while it is out of the picture.
    pub fn next(&mut self, pic: Grey) -> Option<Way> {
        let far = pic.h.max(pic.w);
        if !self.gone && !self.last.are_at(pic, self.at) {
            let of = |m: &Marks| match m.enough() {
                true => m.find(pic, places(self.at, far)),
                false => None,
            };
            let there = of(&self.last).or_else(|| of(&self.first));
            match there.or_else(|| self.carried(pic)) {
                Some(at) => self.at = at,
                // It has changed where it is. Only how it looks now can be followed from here.
                None => self.last = self.marks(pic),
            }
            self.gone = shown(self.at, self.size, pic) < LEAST;
        } else if self.gone {
            if let Some(at) = self.carried(pic) {
                self.at = at;
            }
            let near = shown(self.at, self.size, pic) >= LEAST;
            let up = (-pic.h..=pic.h).map(|d| (self.at.0, self.at.1 + d));
            let back = match self.first.enough() {
                true => self.first.find(pic, up),
                false => near.then_some(self.at),
            };
            if let Some(at) = back {
                (self.at, self.gone) = (at, false);
                self.last = self.marks(pic);
            }
        }
        self.was.copy_from_slice(pic.px);
        (shown(self.at, self.size, pic) > 0.0).then_some(self.at)
    }

    fn marks(&self, pic: Grey) -> Marks {
        let area: Area = [self.at.0, self.at.1, self.size.0, self.size.1];
        Marks::of(pic, area, |x, y| pic.at(x, y).is_some())
    }

    // Where it is when it goes along with what moves around it: everything above and below it that has changed.
    fn carried(&self, pic: Grey) -> Option<Way> {
        let was = Grey {
            px: &self.was,
            ..pic
        };
        let left = self.at.0.clamp(0, pic.w - 1);
        let wide = (self.at.0 + self.size.0).clamp(left + 1, pic.w) - left;
        let new = |x: i32, y: i32| {
            let (a, b) = (was.at(x, y), pic.at(x, y));
            a.zip(b).is_some_and(|(a, b)| a.abs_diff(b) > 16)
        };
        let marks = Marks::of(was, [left, 0, wide, pic.h], new);
        if !marks.enough() {
            return None;
        }
        let (x, y) = marks.find(pic, places((left, 0), pic.h * 3 / 5).skip(1))?;
        Some((self.at.0 + x - left, self.at.1 + y))
    }
}

#[cfg(test)]
#[path = "follow_tests.rs"]
mod tests;
