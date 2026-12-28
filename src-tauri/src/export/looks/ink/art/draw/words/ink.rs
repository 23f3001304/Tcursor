use super::ring::Ring;
use super::set::{Laid, Put};
use super::typing;
use crate::edit::art::part::moves::Move;
use crate::export::looks::ink::art::live::Live;
use crate::export::looks::ink::art::part::due::Over;
use crate::export::looks::ink::art::part::moved::Moved;
use crate::export::looks::ink::pen::paint::Paint;
use crate::export::looks::ink::pen::{Edge, Pen, FILL};
use std::ops::Range;

// How far from its edge a letter can be blurred, in ems.
pub const BLUR: f32 = 0.19;
const BLINKS: f32 = 1.06;

// Words that come and go one after the other, each `each` seconds later than the one before it.
pub struct Steps<'a> {
    pub live: &'a Live<'a>,
    pub over: Over<'a>,
}

pub struct Dress<'a> {
    pub paint: Paint,
    pub shade: f32,
    // The words in stars, and the pen that has run over so much of them.
    pub star: Option<Paint>,
    pub mark: Option<(Paint, f32)>,
    // How much is typed, and how much there is of the caret behind it.
    pub typed: f32,
    pub caret: f32,
    pub t: f32,
    // How large the circle is that they run around. 0 is none.
    pub ring: f32,
    // How blurred they are now, and whether they ever are.
    pub soft: f32,
    pub blurs: bool,
    // How large the letters are, for a caret that no letter stands beside.
    pub size: f32,
    pub steps: Option<Steps<'a>>,
}

impl Dress<'_> {
    pub fn plain(paint: Paint, shade: f32) -> Self {
        Dress {
            paint,
            shade,
            star: None,
            mark: None,
            typed: 1.0,
            caret: 0.0,
            t: 0.0,
            ring: 0.0,
            soft: 0.0,
            blurs: false,
            size: 0.0,
            steps: None,
        }
    }
}

impl Steps<'_> {
    // The word with this number, which comes from as far away as its letters are half high.
    fn of(&self, nth: usize, words: usize, size: f32) -> Moved {
        let near = |m: Option<&Move>| {
            m.map(|m| Move {
                far: m.far.or(Some(size / 2.0)),
                ..m.clone()
            })
        };
        let (come, go) = (near(self.over.come), near(self.over.go));
        let step = |m: &Option<Move>, n: usize| m.as_ref().map_or(0.0, |m| m.each * n as f32);
        let late = self.over.late + step(&come, nth);
        let soon = self.over.soon + step(&go, words - 1 - nth);
        Moved::of(come.as_ref(), go.as_ref(), self.live, late, soon)
    }
}

fn letters(pen: &mut Pen, p: &Put, on: Range<usize>, soft: f32, paint: Paint, shade: f32) {
    let (b, [x, y]) = (&p.block, p.at);
    if shade > 0.0 {
        let soft = Paint::from([0.02, 0.04, 0.09]).thin(0.7 * shade * paint.alphas[0]);
        let e = Edge::soft(b.size * 0.14);
        pen.some(b, on.clone(), x, y + b.size * 0.04, e, soft);
    }
    let e = match soft > 0.01 {
        true => Edge::soft(b.size * BLUR * soft),
        false => FILL,
    };
    pen.some(b, on, x, y, e, paint);
}

// A felt pen that runs over the words in stars, line after line.
fn marked(pen: &mut Pen, all: &Laid, p: Paint, much: f32) {
    let mut lines: Vec<([f32; 4], f32)> = Vec::new();
    for Put { block, at, .. } in all.all.iter().filter(|p| p.star) {
        let mut row = usize::MAX;
        for s in &block.spots {
            let x = [s.x + at[0], s.x + s.wide + at[0]];
            if s.row != row {
                let y = s.y + at[1];
                lines.push(([x[0], y, x[1], y], block.size));
                row = s.row;
            }
            let on = &mut lines.last_mut().expect("the row was just begun").0;
            (on[0], on[2]) = (on[0].min(x[0]), on[2].max(x[1]));
        }
    }
    let whole: f32 = lines.iter().map(|(b, _)| b[2] - b[0]).sum();
    let mut left = much * whole;
    for ([x0, y, x1, _], size) in lines {
        let part = (left / (x1 - x0).max(1e-3)).clamp(0.0, 1.0);
        left -= x1 - x0;
        if part > 0.0 {
            let (a, b) = (x0 - size * 0.08, x1 + size * 0.08);
            let on = [a, y - size * 0.56, a + (b - a) * part, y + size * 0.54];
            pen.fill(on, size * 0.12, p);
        }
    }
}

pub fn ink(pen: &mut Pen, all: &Laid, [x, y]: [f32; 2], how: &Dress) {
    let k = all.k;
    let into = |q: [f32; 2]| [(q[0] - x) * k, (q[1] - y) * k];
    let own = |p: Paint| Paint {
        from: into(p.from),
        to: into(p.to),
        ..p
    };
    let paints = [how.paint, how.star.unwrap_or(how.paint)].map(own);
    let typed = match how.typed >= 1.0 {
        true => usize::MAX,
        false => typing::there(all, how.typed),
    };
    let words = all.words();
    let ring = Ring::of(all, how.ring);
    let letters = |pen: &mut Pen, p: &Put, on: Range<usize>, soft: f32, paint: Paint| match &ring {
        Some(ring) => ring.each(pen, p, on, |pen, one| {
            letters(pen, p, one, soft, paint, how.shade)
        }),
        None => letters(pen, p, on, soft, paint, how.shade),
    };
    // Letters that are ever blurred are kept in a grain that knows so much around them, all of the time.
    let known = pen.far;
    pen.far = match how.blurs {
        true => known.max(BLUR),
        false => known,
    };
    pen.apart(|pen| {
        pen.shift(x, y);
        let small = |pen: &mut Pen| pen.scale(1.0 / k, 1.0 / k);
        if let Some((p, much)) = how.mark.filter(|m| m.1 > 0.0) {
            pen.apart(|pen| {
                small(pen);
                marked(pen, all, own(p), much);
            });
        }
        let mut left = typed;
        for p in &all.all {
            pen.know(&p.block);
            let many = p.block.spots.len();
            let on = 0..left.min(many);
            left = left.saturating_sub(many);
            let paint = paints[p.star as usize];
            let Some(steps) = &how.steps else {
                pen.apart(|pen| {
                    small(pen);
                    letters(pen, p, on, how.soft, paint);
                });
                continue;
            };
            for (nth, own) in &p.words {
                let size = p.block.size / k;
                let moved = steps.of(*nth, words, size);
                let [a, b] = p.block.span(own.clone()).map(|v| (v + p.at[0]) / k);
                let mid = (p.block.spots[own.start].y + p.at[1]) / k;
                let at = [a, mid - size * 0.6, b - a, size * 1.2];
                let mut middle = [(a + b) / 2.0, mid];
                if let Some(ring) = &ring {
                    middle = ring.at(middle);
                }
                pen.apart(|pen| {
                    moved.apply(pen, at, middle);
                    small(pen);
                    if pen.alpha > 0.002 {
                        letters(pen, p, own.clone(), moved.blur(), paint);
                    }
                });
            }
        }
        // While somebody types it stands still.
        let types = how.typed > 0.0 && how.typed < 1.0;
        let seen = types || (how.t / BLINKS).fract() < 0.55;
        if how.caret > 0.0 && seen {
            small(pen);
            let usual = [0.0, 0.0, how.size * k];
            let [x, y, size] = typing::next(all, typed).unwrap_or(usual);
            let x = x + size * 0.05;
            let on = [x, y - size * 0.56, x + size * 0.055, y + size * 0.5];
            pen.fill(on, size * 0.02, paints[0].thin(how.caret));
        }
    });
    pen.far = known;
}
