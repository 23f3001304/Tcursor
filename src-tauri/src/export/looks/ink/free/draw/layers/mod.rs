mod below;

use super::tint::{blend, fill, over, ramp, tones, Field};
use super::{Item, Ready, TALL};
use crate::edit::words::ink::Over;
use crate::export::looks::ink::free::own;
use crate::export::looks::ink::free::set::Bit;
use crate::export::looks::ink::kit::rnd;
use crate::export::looks::ink::letters::block::Block;
use crate::export::looks::ink::pen::paint::{Paint, Rgb};
use crate::export::looks::ink::pen::{Edge, Pen, FILL};

const WRONG: &str = "ABCDEFGHJKLMNPRSTUVWXYZ0123456789#%&/<>*+=";
const DIGITS: &str = "0123456789.,-";
// The parts of a letter's height that a setting of 1 stands for.
const RIM: f32 = 0.12;
const BOLD: f32 = 0.045;
const BLUR: f32 = 0.2;

// The letters of one item with everything that is the same for all of them.
pub struct Brush<'a> {
    it: &'a Item<'a>,
    tones: Vec<Rgb>,
    accent: Vec<Rgb>,
    // The straight boxes of the words, for colours that run over them.
    words: Vec<[f32; 4]>,
    count: f32,
}

impl<'a> Brush<'a> {
    // INVARIANT: every sign that will ever be shown is kept here, in every frame, so that the atlas is
    // made once. Only letters whose weight or width moves are other ones each time.
    pub fn of(it: &'a Item<'a>, pen: &mut Pen) -> Brush<'a> {
        let w = it.w;
        let poses = || std::iter::once(&w.from).chain(w.steps.iter().map(|s| &s.to));
        let blurs = poses().any(|p| p.blur > 0.0)
            || w.waves.iter().any(|v| v.what as usize == 11)
            || w.play.iter().any(|p| !p.blur.is_empty());
        let edges = [
            w.ink.rim * RIM + BOLD,
            if w.ink.glow > 0.0 || blurs { 0.19 } else { 0.0 },
        ];
        pen.far = edges[0].max(edges[1]);
        let wrong = poses().any(|p| p.wrong > 0.0) || w.play.iter().any(|p| !p.wrong.is_empty());
        for (i, b) in it.set.blocks.iter().enumerate() {
            if !b.spots.is_empty() && !it.score.recuts {
                pen.adopt(b.clone());
            }
            let counts = it
                .set
                .bits
                .iter()
                .any(|c| c.block == i && c.count.is_some());
            for (_, signs) in [(wrong, WRONG), (counts, DIGITS)].iter().filter(|s| s.0) {
                pen.stock(signs, b.text.style, b.size);
            }
        }
        let own = tones(&w.ink.tones);
        let accent = match w.accent.tones.is_empty() {
            true => own.clone(),
            false => tones(&w.accent.tones),
        };
        let mut words = vec![[f32::MAX, f32::MAX, f32::MIN, f32::MIN]; it.set.words];
        for b in &it.set.bits {
            let (on, half) = (&mut words[b.word], b.wide / 2.0);
            on[0] = on[0].min(b.mid[0] - half);
            on[2] = on[2].max(b.mid[0] + half);
            on[1] = on[1].min(b.mid[1] - b.size * TALL);
            on[3] = on[3].max(b.mid[1] + b.size * TALL);
        }
        let from = it.score.come * 0.25;
        let long = (it.score.go - from).clamp(0.05, 1.9);
        Brush {
            it,
            tones: own,
            accent,
            words,
            count: 1.0 - (1.0 - ((it.t - from) / long).clamp(0.0, 1.0)).powi(3),
        }
    }

    fn hollow(&self, b: &Bit) -> bool {
        let w = self.it.w;
        w.accent.hollow.filter(|_| b.accent).unwrap_or(w.ink.hollow)
    }

    // The letter itself, or the sign that stands in its place right now, around 0, 0.
    fn stamp(&self, pen: &mut Pen, r: &Ready, e: Edge, p: Paint) {
        let b = &r.on;
        let block: &Block = &self.it.set.blocks[b.block];
        let drop = block.text.style.face().drop;
        let put = |pen: &mut Pen, c: char| {
            let Some(g) = block.text.style.face().glyph(c) else {
                return;
            };
            let g = b.own.map_or(g, |own| g.recut(own.cut.axes()));
            pen.sole(g, block.size, drop, e, p);
        };
        if let Some((n, behind)) = b.count {
            let now = self.it.set.counts[n].at(self.count);
            if let Some(c) = now.chars().rev().nth(behind) {
                put(pen, c);
            }
            return;
        }
        let shown = b.on.len() == 1 && rnd(r.bit + 1, 77.0) >= r.wrong;
        if r.wrong <= 0.0 || shown || block.whole(b.on.start).is_some() {
            return match b.own {
                Some(g) => pen.sole(g, block.size, drop, e, p),
                None => pen.letter(block, &b.on, e, p),
            };
        }
        let nth = rnd(r.bit + 1, 3.0 + (self.it.run * 18.0).floor()) * WRONG.len() as f32;
        put(pen, WRONG.as_bytes()[nth as usize % WRONG.len()] as char);
    }

    fn with(&self, pen: &mut Pen, r: &Ready, draw: impl FnOnce(&mut Pen)) {
        pen.apart(|pen| {
            (pen.at, pen.clip) = (r.turn, r.clip);
            pen.alpha *= r.alpha;
            pen.dust = r.dust;
            draw(pen);
        });
    }

    // The box around everything a colour or a texture is laid over, for one letter.
    fn field(&self, b: &Bit, o: Over) -> [f32; 4] {
        let [x, y] = b.mid;
        let half = [b.wide / 2.0, b.size * TALL];
        let row = self.it.set.rows[b.line].on;
        match over(o) {
            0 => [x - half[0], y - half[1], x + half[0], y + half[1]],
            1 => self.words[b.word],
            2 => [row[0], y - half[1], row[2], y + half[1]],
            _ => {
                let (w, h) = (self.it.set.wide / 2.0, self.it.set.high / 2.0);
                [-w, -h, w, h]
            }
        }
    }

    // What a letter is made of, as the pen wants it. `only_holes` is for what lies below its face.
    fn stuff(&self, r: &Ready, only_holes: bool) -> [[f32; 4]; 2] {
        let (b, w) = (&r.on, self.it.w);
        let (which, s) = (own::which(w, b.accent), own::stuff_of(w, b.accent));
        if which == 0.0 || (only_holes && s.cover.is_empty()) {
            return [[0.0; 4]; 2];
        }
        let on = self.field(b, s.over);
        let mid = [
            b.mid[0] - (on[0] + on[2]) / 2.0,
            b.mid[1] - (on[1] + on[3]) / 2.0,
        ];
        let half = [(on[2] - on[0]) / 2.0, (on[3] - on[1]) / 2.0];
        let nth = r.bit as f32 + rnd(r.bit + 1, 6.1) * 0.999;
        let which = which + if only_holes { 10.0 } else { 0.0 };
        [
            [mid[0], mid[1], self.it.set.size, which],
            [half[0], half[1], nth, r.there],
        ]
    }

    fn paint(&self, r: &Ready) -> Paint {
        let (b, ink) = (&r.on, &self.it.w.ink);
        let [x, y] = b.mid;
        let half = [b.wide / 2.0, b.size * TALL];
        let on = self.field(b, ink.over);
        let field = Field {
            mid: [(on[0] + on[2]) / 2.0 - x, (on[1] + on[3]) / 2.0 - y],
            half: [(on[2] - on[0]) / 2.0, (on[3] - on[1]) / 2.0],
        };
        let own = if b.accent { &self.accent } else { &self.tones };
        let mut p = match own::stuff_of(self.it.w, b.accent).tone.is_empty() {
            true => fill(own, ink, self.it.run, &field, half),
            false => ramp(own, ink.flow, self.it.run),
        };
        let [red, green, blue, much] = r.tone;
        let lit = 0.42 + 0.58 * r.solid.faces().max(0.0);
        p.tones = p.tones.map(|c| {
            let c = if much > 0.0 {
                blend(c, [red, green, blue], much)
            } else {
                c
            };
            if lit < 0.999 {
                c.map(|v| v * lit)
            } else {
                c
            }
        });
        p
    }

    // Only the line around a letter.
    fn line(&self, r: &Ready) -> Edge {
        let (size, rim) = (r.on.size, self.it.w.ink.rim);
        let wide = if rim > 0.0 { rim } else { 0.3 } * RIM * size;
        let wide = wide.max(1.6);
        Edge {
            outer: wide * 0.35 + r.bold * BOLD * size,
            inner: -wide * 0.65,
            soft: 0.0,
        }
    }

    fn edge(&self, r: &Ready) -> Edge {
        let b = &r.on;
        let (bold, soft) = (r.bold * BOLD * b.size, r.blur * BLUR * b.size);
        if self.hollow(b) {
            return self.line(r);
        }
        match bold == 0.0 && soft < 0.3 {
            true => FILL,
            false => Edge {
                outer: bold,
                soft: if soft < 0.3 { 0.0 } else { soft },
                ..FILL
            },
        }
    }

    pub fn ghost(&self, pen: &mut Pen, r: &Ready, near: f32) {
        self.with(pen, r, |pen| {
            pen.alpha *= 0.42 * self.it.w.trail * near;
            pen.stuff = self.stuff(r, false);
            self.stamp(pen, r, self.edge(r), self.paint(r));
        });
    }

    pub fn echo(&self, pen: &mut Pen, r: &Ready, much: f32, hollow: bool) {
        self.with(pen, r, |pen| {
            pen.alpha *= much;
            pen.stuff = self.stuff(r, false);
            let e = if hollow { self.line(r) } else { self.edge(r) };
            self.stamp(pen, r, e, self.paint(r));
        });
    }
}
