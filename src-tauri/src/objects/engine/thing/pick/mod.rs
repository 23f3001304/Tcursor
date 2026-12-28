// Which of the model's answers somebody means who clicks on a thing. The model gives several for one click: a part,
// a larger part, the whole thing. It likes the parts best, and whoever clicks on a car means the car.
mod shape;

use shape::Shape;
pub use shape::MASK;

// Of all fields, a thing that takes more is what is behind everything.
const BEHIND: f32 = 0.7;
const PAGE: f32 = 0.6;
const FEWEST: usize = 12;

// One answer of the model.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub mask: Vec<f32>,
    // What the model itself thinks of it, up to 1.
    pub score: f32,
    pub note: Vec<f32>,
}

// What is known about the picture.
pub struct Scene<'a> {
    pub clicks: &'a [[f32; 2]],
    // Whether it is a recorded page or a program, with cards and buttons.
    pub page: bool,
    // How much wider than high one field of a mask is.
    pub wide: f32,
}

struct Seen {
    look: Look,
    shape: Shape,
    // The answer for the box around it.
    again: Option<(Look, Shape)>,
    // How far the model says the same when it is asked for that box.
    sure: f32,
}

impl Seen {
    fn good(&self) -> f32 {
        self.look.score.max(self.sure)
    }

    fn part(&self) -> f32 {
        self.shape.area as f32 / self.shape.on.len() as f32
    }

    fn card(&self, wide: f32) -> bool {
        let one = |s: &Shape| {
            let [l, t, r, b] = s.sides;
            // One field off at each side is a lot for a small one.
            let rough = 0.7 * (r - l + b - t) as f32 / s.area as f32;
            s.area >= 60 && s.boxed(wide) >= (1.0 - rough).clamp(0.85, 0.93)
        };
        let again = self.again.as_ref().is_some_and(|(_, s)| one(s));
        (one(&self.shape) || again) && (self.sure >= 0.8 || self.shape.firm > 0.9)
    }

    // Whether it is the bar at the head or the foot of the other one.
    fn bar_of(&self, o: &Seen) -> bool {
        let sides = |s: &Seen| s.again.as_ref().map_or(s.shape.sides, |(_, s)| s.sides);
        let (a, b) = (sides(self), sides(o));
        let near = |i: usize| a[i].abs_diff(b[i]) <= 2;
        o.shape.area * 20 > self.shape.area * 23 && near(0) && near(2) && (near(1) || near(3))
    }

    // The second answer has the cleaner edge. It is only taken when it is still all of the thing.
    fn best(self) -> Look {
        let whole = |s: &Shape| self.shape.without(s) * 20 <= self.shape.area;
        let (look, shape) = match self.again {
            Some((l, s)) if whole(&s) => (l, s),
            _ => (self.look, self.shape),
        };
        look.only(&shape)
    }
}

impl Look {
    // Without the specks.
    pub fn only(mut self, s: &Shape) -> Look {
        const NOT: f32 = -10.0;
        let all = self.mask.iter_mut().zip(&s.on);
        all.for_each(|(v, on)| *v = if *on { *v } else { v.min(NOT) });
        self
    }
}

// On a page: the smallest card or, without one, the smallest thing that is no letter. A bar at the head of a window
// is the window.
fn on_page(all: &[Seen], wide: f32) -> Option<usize> {
    let real = |s: &Seen| s.again.is_some() && s.shape.area >= FEWEST && s.part() < PAGE;
    let smallest = |fits: &dyn Fn(&Seen) -> bool| {
        let some = (0..all.len()).filter(|i| real(&all[*i]) && fits(&all[*i]));
        some.min_by_key(|i| all[*i].shape.area)
    };
    let thing = |s: &Seen| s.part() > 0.012 && s.sure >= 0.7 && s.shape.firm >= 0.7;
    let mut got = smallest(&|s| s.card(wide)).or_else(|| smallest(&thing))?;
    let clear = |s: &Seen| s.sure >= 0.7 && s.shape.firm >= 0.6;
    while let Some(next) = smallest(&|s| clear(s) && all[got].bar_of(s)) {
        got = next;
    }
    Some(got)
}

// In a photo or a film: the last answer, which is the whole thing, unless it is no thing at all. `None` when the model
// saw nothing in the last one.
fn in_photo(all: &[Seen], last: Option<usize>, clicks: &[[f32; 2]]) -> Option<usize> {
    let has = |s: &Seen| clicks.iter().all(|c| s.shape.has(*c));
    let of = |i: &usize| (has(&all[*i]), all[*i].look.score);
    let parts = (0..all.len()).filter(|i| Some(*i) != last);
    let part = parts.max_by(|a, b| {
        let (a, b) = (of(a), of(b));
        a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
    });
    let (Some(part), Some(last)) = (part, last) else {
        return part.or(last);
    };
    let (p, w) = (&all[part], &all[last]);
    // A part with a very clear edge may be a thing of its own: one stone on another. Then the whole must be clear too.
    let sharp = p.look.score >= 0.97 && p.shape.firm >= 0.97;
    let firm = w.shape.firm >= if sharp { 0.91 } else { 0.45 };
    let whole = w.again.is_some() && w.part() < BEHIND && firm;
    match whole && w.good() >= p.good().min(0.76) {
        true => Some(last),
        false => Some(part),
    }
}

// `all` are the answers for the clicks, from the smallest part to the whole. `again` asks the model for what is in a
// box: left, top, right and bottom in fields.
pub fn whole(
    all: Vec<Look>,
    at: &Scene,
    mut again: impl FnMut([usize; 4]) -> Result<Look, String>,
) -> Result<Option<Look>, String> {
    let (mut seen, mut last) = (Vec::new(), None);
    let many = all.len();
    for (nth, look) in all.into_iter().enumerate() {
        let Some(shape) = Shape::of(&look.mask, at.clicks) else {
            continue;
        };
        let (mut second, mut sure) = (None, 0.0);
        if shape.area >= FEWEST {
            let look = again(shape.sides)?;
            second = Shape::of(&look.mask, at.clicks).map(|s| (look, s));
            sure = second
                .as_ref()
                .map_or(0.0, |(l, s)| shape.same(s) * l.score);
        }
        if nth + 1 == many {
            last = Some(seen.len());
        }
        seen.push(Seen {
            look,
            shape,
            again: second,
            sure,
        });
    }
    let card = at.page.then(|| on_page(&seen, at.wide)).flatten();
    let got = card.or_else(|| in_photo(&seen, last, at.clicks));
    Ok(got.map(|i| seen.swap_remove(i).best()))
}

#[cfg(test)]
#[path = "pick_tests.rs"]
mod tests;
