pub mod act;
pub mod draw;
pub mod ends;
pub mod measure;
pub mod own;
pub mod set;

use crate::edit::words::place::{Hold, Path, Show, Spot};
use crate::edit::words::Words;
use crate::export::looks::core::space::{put, times};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::pen::turn::{of, Turn, STILL};
use crate::export::looks::ink::pen::{Page, Pen};
use act::play::Hand;
use act::{needs, Score};
use draw::Item;
use set::said::{read, Run};
use set::Set;

pub use ends::tell;

// The most of the page's height that a text takes.
const HIGH: f32 = 0.94;
// The window counts as this many units on its short side for a text that lies on it.
const WINDOW: f32 = 864.0;

// The sheet a text is set on: the page, or the window it lies on.
pub struct Ground {
    pub size: [f32; 2],
    pub base: Turn,
}

impl Ground {
    pub fn of(page: &Page, w: &Words, win: [f32; 2]) -> Ground {
        if w.spot.hold == Hold::Picture {
            return Ground {
                size: page.size,
                base: STILL,
            };
        }
        let k = WINDOW / win[0].min(win[1]).max(1.0);
        let small = 1.0 / k as f64;
        let to_window = [[small, 0.0, 0.0], [0.0, small, 0.0], [0.0, 0.0, 1.0]];
        Ground {
            size: win.map(|v| v * k),
            base: of(&times(&page.on_window, &to_window)),
        }
    }

    // The same without a picture to lie on, from sizes in any unit.
    pub fn flat(w: &Words, page: [f32; 2], win: [f32; 2]) -> Ground {
        let (from, to) = match w.spot.hold {
            Hold::Picture => (page, 1080.0),
            Hold::Window => (win, WINDOW),
        };
        let k = to / from[0].min(from[1]).max(1e-3);
        Ground {
            size: from.map(|v| v * k),
            base: STILL,
        }
    }

    fn room(&self, w: &Words) -> [f32; 2] {
        let [wide, high] = [self.size[0] * w.spot.wide, self.size[1] * HIGH];
        match w.spot.path {
            // A ring as wide as the text may be.
            Path::Circle => {
                let em = w.face.size * 1080.0;
                let d = (wide.min(high) - em).max(em);
                [d * std::f32::consts::PI, high]
            }
            _ => [wide, high],
        }
    }
}

// The same text upright in the middle of the picture, as large as it is where it lies. `on` is the size of the
// window in picture heights, `out` that of the picture in any unit.
pub fn middle(w: &Words, on: [f32; 2], out: [f32; 2]) -> Words {
    let mut own = w.clone();
    own.spot = Spot {
        at: [0.5, 0.5],
        turn: 0.0,
        lean: [0.0; 2],
        hold: Hold::Picture,
        ..w.spot
    };
    if w.spot.hold == Hold::Window {
        let page = [out[0] / out[1], 1.0];
        let short = |v: [f32; 2]| v[0].min(v[1]);
        own.face.size *= 1080.0 / WINDOW * short(on) / short(page);
        own.spot.wide *= on[0] / page[0];
    }
    own
}

// What is seen at one time, with the part of the block it has for itself.
struct Turnout {
    lines: Vec<Vec<Run>>,
    from: f32,
    len: f32,
    words: usize,
}

fn long(run: &[Run]) -> f32 {
    let signs: usize = run.iter().map(|r| r.text.chars().count()).sum();
    1.0 + signs.min(14) as f32 / 10.0
}

// Splits what is typed into single words, each a line of its own.
fn words(lines: &[Vec<Run>]) -> Vec<Vec<Run>> {
    let mut out: Vec<Vec<Run>> = Vec::new();
    let runs = lines.iter().flat_map(|l| l.iter().enumerate());
    for (nth, r) in runs {
        let parts: Vec<&str> = r.text.split_whitespace().collect();
        for (i, part) in parts.into_iter().enumerate() {
            let own = Run {
                text: part.to_string(),
                gap: false,
                ..r.clone()
            };
            match out.last_mut().filter(|_| i == 0 && nth > 0 && !r.gap) {
                Some(word) => word.push(own),
                _ => out.push(vec![own]),
            }
        }
    }
    out
}

// Things that come one after the other in the same place. One begins while the one before it leaves.
fn turnouts(w: &Words, len: f32) -> Vec<Turnout> {
    let mut lines = read(&w.text, w.face.case);
    if w.spot.path == Path::Circle {
        let begins = |(i, mut l): (usize, Vec<Run>)| {
            if let Some(r) = l.first_mut().filter(|_| i > 0) {
                r.gap = true;
            }
            l
        };
        lines = vec![lines.into_iter().enumerate().flat_map(begins).collect()];
    }
    let parts = match w.show {
        Show::Together => {
            return vec![Turnout {
                lines,
                from: 0.0,
                len,
                words: 0,
            }]
        }
        Show::Word => words(&lines),
        Show::Line => lines.into_iter().filter(|l| !l.is_empty()).collect(),
    };
    let all: f32 = parts.iter().map(|p| long(p)).sum();
    let [come, go] = needs(w);
    let many = parts.len();
    let (mut at, mut seen, mut out) = (0.0, 0, Vec::new());
    for (i, p) in parts.into_iter().enumerate() {
        let own = long(&p) / all.max(1e-3) * len;
        let shared = if i + 1 < many {
            come.min(go).min(own * 0.35)
        } else {
            0.0
        };
        let words: usize = p.iter().map(|r| r.text.split_whitespace().count()).sum();
        out.push(Turnout {
            lines: vec![p],
            from: at,
            len: own + shared,
            words: seen,
        });
        (at, seen) = (at + own, seen + words);
    }
    out
}

// The text as it is at this moment. With several turnouts all have one size, so nothing jumps.
pub fn items<'a>(w: &'a Words, ground: &Ground, run: f32, len: f32) -> Vec<Item<'a>> {
    let all = turnouts(w, len);
    let room = ground.room(w);
    let one = |lines: &[Vec<Run>], room| Set::of(lines, w, room);
    let mut least = f32::MAX;
    if w.show != Show::Together && !w.face.fill {
        let sizes = all.iter().map(|t| one(&t.lines, room).size);
        least = sizes.fold(f32::MAX, f32::min);
    }
    let on = |t: &&Turnout| (t.from..t.from + t.len + 1e-3).contains(&run);
    let at = [0, 1].map(|i| ground.size[i] * w.spot.at[i]);
    let reshaped = ends::reshaped(w, run, len);
    let live = all.iter().filter(on).map(|t| {
        let mut own = w.clone();
        own.face.size = w.face.size.min(least / 1080.0);
        let set = Set::of(&t.lines, &own, room);
        Item {
            w,
            score: Score::of(w, &set, t.len, t.words),
            set,
            t: run - t.from,
            run,
            at,
            base: ground.base,
            shaded: w.ink.shadow * (1.0 - reshaped),
        }
    });
    live.collect()
}

pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let Some(w) = n.free else { return };
    let ground = Ground::of(&pen.page, w, n.win);
    pen.own = own::own(w);
    let onto = |p: [f32; 2]| match w.spot.hold {
        Hold::Picture => put(&pen.page.on_window, p),
        Hold::Window => p.map(|v| v * WINDOW / n.win[0].min(n.win[1]).max(1.0)),
    };
    let (pointer, click) = (
        onto(n.pointer),
        n.clicks.last().map(|c| (c.age, onto(c.at))),
    );
    // The picture and the window as they lie on the sheet the text is set on.
    let [a, b] = [onto([0.0; 2]), onto(n.win)];
    let k = match w.spot.hold {
        Hold::Picture => 1.0,
        Hold::Window => {
            let [a, b] = [[0.0; 2], [n.win[0], 0.0]].map(|p| put(&pen.page.on_window, p));
            ground.size[0] / (b[0] - a[0]).hypot(b[1] - a[1]).max(1.0)
        }
    };
    for mut item in items(w, &ground, n.c.run, n.c.len) {
        let em = item.set.size.max(1.0);
        let seen = |p: [f32; 2]| [0, 1].map(|i| (p[i] - item.at[i]) / em);
        let [x, y] = seen([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]);
        item.score.hand = Hand {
            at: seen(pointer),
            click: click.map(|(age, at)| (item.t - age, seen(at))),
            picture: pen.page.size.map(|v| v * k / em),
            window: [x, y, (b[0] - a[0]) / em, (b[1] - a[1]) / em],
        };
        item.draw(pen);
    }
}

#[cfg(test)]
#[path = "free_tests.rs"]
mod tests;
