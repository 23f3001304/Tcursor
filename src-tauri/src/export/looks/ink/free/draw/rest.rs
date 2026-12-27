use super::space::Frame;
use super::{Item, Moment, TALL};
use crate::export::looks::ink::free::set::path::stand;
use crate::export::looks::ink::free::set::{Bit, Row};

// The frames at rest of the words, the lines and the whole text, each with its letters' height.
pub struct Rest {
    pub words: Vec<(Frame, f32)>,
    pub lines: Vec<(Frame, f32)>,
    pub all: (Frame, f32),
}

impl Item<'_> {
    pub(super) fn frame(&self, [x0, y0, x1, y1]: [f32; 4]) -> Frame {
        let mid = [(x0 + x1) / 2.0, (y0 + y1) / 2.0];
        let s = stand(&self.set, &self.w.spot, mid);
        Frame {
            at: s.at,
            turn: s.turn,
            half: [(x1 - x0) / 2.0, (y1 - y0) / 2.0],
        }
    }

    // The straight box around some letters, and the height of the largest of them.
    pub(super) fn around<'b>(
        &self,
        bits: impl Iterator<Item = &'b Bit>,
    ) -> Option<([f32; 4], f32)> {
        let one = |b: &Bit| {
            let ([x, y], half) = (b.mid, b.takes / 2.0);
            let tall = b.size * TALL;
            ([x - half, y - tall, x + half, y + tall], b.size)
        };
        bits.map(one).reduce(|(a, s), (b, z)| {
            let low = |i: usize| a[i].min(b[i]);
            let high = |i: usize| a[i].max(b[i]);
            ([low(0), low(1), high(2), high(3)], s.max(z))
        })
    }

    pub(super) fn rest(&self, m: &Moment) -> Rest {
        let bits = &m.bits;
        let framed = |b: Option<([f32; 4], f32)>| {
            b.map_or((Frame::default(), 1.0), |(on, size)| (self.frame(on), size))
        };
        let mut words: Vec<Vec<&Bit>> = vec![Vec::new(); self.set.words];
        bits.iter().for_each(|b| words[b.word].push(b));
        let line = |r: &Row| framed(self.around(bits[r.bits.clone()].iter()));
        let half = [self.set.wide / 2.0, self.set.high / 2.0];
        Rest {
            words: words
                .into_iter()
                .map(|w| framed(self.around(w.into_iter())))
                .collect(),
            lines: self.set.rows.iter().map(line).collect(),
            all: (
                Frame {
                    half,
                    ..Frame::default()
                },
                self.set.size,
            ),
        }
    }
}
