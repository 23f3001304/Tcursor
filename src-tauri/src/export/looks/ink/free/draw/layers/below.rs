use super::{Brush, BLUR, BOLD, RIM};
use crate::export::looks::core::space::smooth;
use crate::export::looks::ink::free::draw::tint::{blend, tone};
use crate::export::looks::ink::free::draw::Ready;
use crate::export::looks::ink::pen::paint::{hex, light, on, Paint, Rgb, NIGHT};
use crate::export::looks::ink::pen::turn::after;
use crate::export::looks::ink::pen::write::{Emoji, Shade};
use crate::export::looks::ink::pen::{Edge, Pen, FILL};

const WHITE: Rgb = hex(0xffffff);
const DEEP: f32 = 0.5;
const GLOW: [(f32, f32); 2] = [(0.17, 0.6), (0.06, 0.8)];

// A blurred letter has no rim and no light on it.
fn sharp(r: &Ready) -> f32 {
    (1.0 - r.blur / 0.3).max(0.0)
}

impl Brush<'_> {
    // These letters, what lies below them first.
    pub fn whole(&self, pen: &mut Pen, all: &[&Ready]) {
        let ink = &self.it.w.ink;
        let plated = matches!(self.it.w.back.kind as usize, 1..=3);
        if self.it.shaded > 0.0 && !plated {
            all.iter().for_each(|r| self.shadow(pen, r));
        }
        if ink.glow > 0.0 {
            GLOW.iter()
                .for_each(|g| all.iter().for_each(|r| self.glow(pen, r, *g)));
        }
        if ink.deep > 0.0 {
            all.iter().for_each(|r| self.deep(pen, r));
        }
        if ink.rim > 0.0 {
            all.iter().for_each(|r| self.rim(pen, r));
        }
        for r in all {
            self.with(pen, r, |pen| {
                pen.stuff = self.stuff(r, false);
                self.stamp(pen, r, self.edge(r), self.paint(r))
            });
        }
        if ink.shine > 0.0 {
            all.iter().for_each(|r| self.shine(pen, r));
        }
    }

    fn first(&self, r: &Ready) -> Rgb {
        let own = if r.on.accent {
            &self.accent
        } else {
            &self.tones
        };
        own.iter()
            .copied()
            .max_by(|a, b| light(*a).total_cmp(&light(*b)))
            .unwrap_or(WHITE)
    }

    fn shadow(&self, pen: &mut Pen, r: &Ready) {
        let size = r.on.size;
        let k = (size / 150.0).clamp(0.3, 1.7);
        let s = Shade::of(self.first(r), self.it.shaded * 1.6);
        self.with(pen, r, |pen| {
            pen.shift(0.0, s.down * k);
            let soft = s.by * k + r.blur * BLUR * size;
            let p = Paint::from(s.tone).thin(s.alpha / (1.0 + r.blur * 2.0));
            self.stamp(pen, r, Edge::soft(soft), p);
        });
    }

    fn glow(&self, pen: &mut Pen, r: &Ready, (far, much): (f32, f32)) {
        let ink = &self.it.w.ink;
        let c = tone(&ink.glow_tone, self.first(r));
        self.with(pen, r, |pen| {
            let e = Edge {
                outer: far * 0.25 * r.on.size,
                ..Edge::soft(far * r.on.size)
            };
            self.stamp(pen, r, e, Paint::from(c).thin(much * ink.glow));
        });
    }

    // Thick letters: the same letter again and again, each time a little farther back.
    fn deep(&self, pen: &mut Pen, r: &Ready) {
        let (b, ink) = (&r.on, &self.it.w.ink);
        let long = ink.deep * DEEP * b.size;
        let many = (long / 1.7).clamp(3.0, 30.0) as usize;
        let usual = blend(self.first(r).map(|v| v * 0.45), NIGHT, 0.25);
        let side = tone(&ink.deep_tone, usual);
        let e = Edge {
            soft: 0.0,
            ..self.edge(r)
        };
        // So many layers of a letter that is on its way must not add up to a solid one.
        let thin = 1.0 - (1.0 - r.alpha * r.alpha).powf(1.0 / many.min(7) as f32);
        for k in (1..=many).rev() {
            let far = k as f32 / many as f32;
            let at = r.solid.moved(0.0, long * far * 0.36, -long * far);
            let Some(turn) = at.seen(self.it.at, [b.size * 0.6; 2]) else {
                continue;
            };
            let c = blend(side, side.map(|v| v * 0.55), far);
            self.with(pen, r, |pen| {
                pen.at = after(&self.it.base, &turn);
                pen.alpha *= if r.alpha < 0.999 { thin / r.alpha } else { 1.0 };
                pen.emoji = Emoji::Shape;
                pen.stuff = self.stuff(r, true);
                self.stamp(pen, r, e, Paint::from(c));
            });
        }
    }

    fn rim(&self, pen: &mut Pen, r: &Ready) {
        let (b, ink) = (&r.on, &self.it.w.ink);
        if self.hollow(b) || sharp(r) <= 0.0 {
            return;
        }
        let e = Edge {
            outer: (ink.rim * RIM + r.bold * BOLD) * b.size,
            ..FILL
        };
        let c = tone(&ink.rim_tone, on(self.first(r)));
        self.with(pen, r, |pen| {
            pen.alpha *= sharp(r);
            pen.stuff = self.stuff(r, true);
            self.stamp(pen, r, e, Paint::from(c));
        });
    }

    // A band of light that runs over the whole text now and then.
    fn shine(&self, pen: &mut Pen, r: &Ready) {
        let (b, wide) = (&r.on, self.it.set.wide.max(1.0));
        let part = (self.it.run / 3.2 + 0.72).rem_euclid(1.0) / 0.55;
        let half = (0.13 * wide).clamp(b.size * 0.5, b.size * 2.4);
        let x = -wide / 2.0 - half * 2.0 + part * (wide + half * 4.0) - b.mid[0];
        if x.abs() > half * 1.6 + b.wide || sharp(r) <= 0.0 {
            return;
        }
        let much = self.it.w.ink.shine * smooth(part, 0.0, 0.1) * sharp(r);
        let stops = [
            (WHITE, 0.0),
            (WHITE, 0.95 * much),
            (WHITE, 0.0),
            (WHITE, 0.0),
        ];
        let lean = b.size * 0.4;
        let p = Paint::four(stops, [0.5, 1.0], [x - half, -lean], [x + half, lean]);
        self.with(pen, r, |pen| {
            pen.emoji = Emoji::Shape;
            self.stamp(pen, r, self.edge(r), p);
        });
    }
}
