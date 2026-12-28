use super::super::super::live::Live;
use super::super::super::places::Frame;
use super::super::super::unit;
use crate::export::looks::ink::letters::fonts::pictured::SHARP;
use crate::export::looks::ink::pen::turn::{put, undo};
use crate::export::looks::ink::pen::Pen;
use crate::export::looks::solid::{Place, Window};

// The most pixels of one picture. More of them take too long to be drawn for every frame.
const MOST: f32 = 2.4e6;
// How far beyond the edge of the page a stage goes on, in parts of its shorter side, for what still moves it.
const OVER: f32 = 0.04;

// The box that is looked at, what lies around it, and the corner from which the places of the things count.
pub struct Around {
    pub on: Frame,
    pub room: f32,
    pub corner: [f32; 2],
}

impl Around {
    pub fn whole(&self) -> Frame {
        let ([x, y, w, h], m) = (self.on, self.room);
        [x - m, y - m, w + 2.0 * m, h + 2.0 * m]
    }

    // From the units of the sheet, with y up, to those of the scene.
    pub fn root(&self) -> Place {
        let ([x, y, w, h], [.., rw, rh]) = (self.on, self.whole());
        let k = 1.0 / rw.min(rh).max(1.0);
        let mid = [
            self.corner[0] - x - w / 2.0,
            y + h / 2.0 - self.corner[1],
            0.0,
        ];
        Place::sized([k; 3]).after(&Place::at(mid))
    }
}

// How wide and high a box of a drawing can be seen, when that is larger than the page.
pub fn free(pen: &Pen, l: &Live, [_, _, w, h]: Frame) -> [f32; 2] {
    let k = match l.deep {
        0 => unit(l.art, pen.page.size).max(1e-6),
        _ => return [w, h],
    };
    let [pw, ph] = pen.page.size;
    [w.min(pw / k), h.min(ph / k)]
}

// How the picture of a stage ends: its light and shadows go out before its box does, it is cut off there, or its floor
// goes on to the edge of the page.
#[derive(Clone, Copy, PartialEq)]
pub enum End {
    Soft,
    Sharp,
    Page,
}

fn leans(pen: &Pen) -> bool {
    pen.at[6] != 0.0 || pen.at[7] != 0.0
}

impl End {
    // Where the edge of the page is cannot be said in the units of one that leans.
    fn on(self, pen: &Pen) -> End {
        match self {
            End::Page if leans(pen) => End::Soft,
            own => own,
        }
    }
}

// The part of a box of the sheet that lies on the page. None when nothing of it does.
fn open(pen: &Pen, on: Frame, end: End) -> Option<Frame> {
    let m = &pen.at;
    if leans(pen) {
        return Some(on);
    }
    let [w, h] = pen.page.size;
    let more = w.min(h) * OVER;
    let back = undo(m);
    let ends = [
        [-more; 2],
        [w + more, -more],
        [-more, h + more],
        [w + more, h + more],
    ];
    let ends = ends.map(|p| put(&back, p));
    let [(x0, x1), (y0, y1)] = [0, 1].map(|i| {
        let lo = ends.iter().fold(f32::MAX, |v, p| v.min(p[i]));
        let hi = ends.iter().fold(f32::MIN, |v, p| v.max(p[i]));
        match end {
            End::Page => (lo, hi),
            _ => (lo.max(on[i]), hi.min(on[i] + on[i + 2])),
        }
    });
    (x0 < x1 && y0 < y1).then_some([x0, y0, x1 - x0, y1 - y0])
}

// Remembers which part of a box can be seen, for a page that is drawn twice.
pub fn note(pen: &mut Pen, all: Frame, end: End) {
    let Some([x, y, w, h]) = open(pen, all, end.on(pen)) else {
        return;
    };
    let on = |x: f32, y: f32| [(x - all[0]) / all[2], (y - all[1]) / all[3]];
    let ([x0, y0], [x1, y1]) = (on(x, y), on(x + w, y + h));
    let had = pen.seen.entry(pen.mark).or_insert([x0, y0, x1, y1]);
    let [a, b, c, d] = *had;
    *had = [a.min(x0), b.min(y0), c.max(x1), d.max(y1)];
}

// Which pixels of a stage are drawn, how many, and the box they fill on the sheet: as many as it takes on the page,
// so that none of them is drawn twice, and none beyond its edge. A page that is drawn twice gets the same picture both
// times, although the box lies elsewhere.
pub fn pixels(pen: &mut Pen, all: Frame, end: End) -> Option<(Window, [usize; 2], Frame)> {
    let had = pen.drawn.get(&pen.mark).copied();
    let (window, size) = match had {
        Some(had) => had,
        None => chosen(pen, all, end)?,
    };
    pen.drawn.insert(pen.mark, (window, size));
    let k = [0, 1].map(|i| all[i + 2] / window.of[i] as f32);
    let [x, y] = [0, 1].map(|i| all[i] + window.from[i] as f32 * k[i]);
    let on = [x, y, size[0] as f32 * k[0], size[1] as f32 * k[1]];
    Some((window, size, on))
}

fn chosen(pen: &Pen, all: Frame, end: End) -> Option<(Window, [usize; 2])> {
    let end = end.on(pen);
    let seen = match pen.seen.get(&pen.mark) {
        Some([a, b, c, d]) => {
            let [x, y, w, h] = all;
            [x + a * w, y + b * h, (c - a) * w, (d - b) * h]
        }
        None => open(pen, all, end)?,
    };
    let k = pen.grows() * pen.page.k;
    let (w, h) = (seen[2] * k, seen[3] * k);
    let most = (SHARP / w.max(h)).min((MOST / (w * h).max(1.0)).sqrt());
    let of = [all[2], all[3]].map(|v| (v * k * most.min(1.0)).round().max(1.0));
    let ends = |i: usize| {
        let k = of[i] / all[i + 2];
        let from = ((seen[i] - all[i]) * k + 0.01).floor();
        let to = ((seen[i] + seen[i + 2] - all[i]) * k - 0.01).ceil();
        let (from, to) = match end {
            End::Page => (from, to),
            _ => (from.max(0.0), to.min(of[i])),
        };
        (from as i32, (to - from).max(1.0) as usize)
    };
    let [x, y] = [ends(0), ends(1)];
    let window = Window {
        from: [x.0, y.0],
        of: of.map(|v| v as usize),
        fades: end == End::Soft,
    };
    Some((window, [x.1, y.1]))
}

#[cfg(test)]
#[path = "around_tests.rs"]
mod tests;
