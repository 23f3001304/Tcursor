use super::{Bit, Set};
use crate::edit::words::ink::Side;
use crate::export::looks::ink::letters::fonts::cut::{Axes, WIDTH};
use crate::export::looks::ink::letters::fonts::Glyph;

// What a letter's weight and width are changed by, and how much of its place it takes, and its word of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grown {
    pub weight: f32,
    pub width: f32,
    pub room: f32,
    pub word: f32,
}

pub const SAME: Grown = Grown {
    weight: 0.0,
    width: 0.0,
    room: 1.0,
    word: 1.0,
};

fn grown(g: &Glyph, by: &Grown, more: f32) -> Axes {
    let a = g.cut.axes();
    Axes {
        weight: a.weight + by.weight,
        width: a.width + by.width + more,
        ..a
    }
    .within()
}

// How much wider all letters of a line have to be drawn for it to stay as long as it was.
fn made_up(bits: &[Bit], by: &[Grown]) -> f32 {
    let long = |more: f32| {
        let one = |(b, by): (&Bit, &Grown)| {
            let g = b.own?;
            Some(g.wide_in(grown(&g, by, more)) * b.size)
        };
        bits.iter().zip(by).filter_map(one).sum::<f32>()
    };
    let own = bits.iter().filter(|b| b.own.is_some());
    let want: f32 = own.map(|b| b.wide).sum();
    let (mut lo, mut hi) = (-WIDTH[1], WIDTH[1]);
    for _ in 0..14 {
        let mid = (lo + hi) / 2.0;
        if long(mid) < want {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) / 2.0
}

// How much of the space in front of a letter is left. It goes with the letter, with everything before it, and with
// the end of a word that is only half there: a whole word that is gone takes one space along, not two.
struct Gaps {
    last: Option<(usize, f32)>,
    before: f32,
    most: f32,
}

impl Gaps {
    fn next(&mut self, word: usize, room: f32) -> f32 {
        let new = self.last.is_some_and(|l| l.0 != word);
        let left = match self.last {
            Some((_, last)) if new && self.most > 1e-3 => (last / self.most).min(1.0),
            _ => 1.0,
        };
        self.most = if new { room } else { self.most.max(room) };
        let there = self.before.min(1.0) * room.min(1.0) * left;
        self.before = self.before.max(room);
        self.last = Some((word, room));
        there
    }
}

// The place of a word gets larger or smaller around it. Its letters stay together as they are.
fn together(out: &mut [Bit], word: &[usize], gaps: &[f32], by: &[Grown]) {
    let (from, to) = (&out[word[0]], &out[word[word.len() - 1]]);
    let [from, to] = [from.mid[0] - from.takes / 2.0, to.mid[0] + to.takes / 2.0];
    let mut x = 0.0;
    for (nth, &i) in word.iter().enumerate() {
        let (b, room) = (&mut out[i], by[i].room);
        x += if nth > 0 {
            gaps[i] * room.min(1.0)
        } else {
            0.0
        };
        b.aside = x + b.wide * room / 2.0 - b.mid[0];
        x += b.wide * room;
    }
    let mid = (from + to - x) / 2.0;
    word.iter().for_each(|i| out[*i].aside += mid);
}

impl Set {
    // The letters with these weights, widths and rooms, each line set anew around them. With `steady` it stays as
    // long as it is.
    pub fn grown(&self, by: &[Grown], side: Side, steady: bool) -> Vec<Bit> {
        let mut out = self.bits.clone();
        let mut between = vec![0.0; out.len()];
        for row in &self.rows {
            let on = row.bits.clone();
            let own = &by[on.clone()];
            if own.iter().all(|b| *b == SAME) {
                continue;
            }
            let cut = own.iter().any(|b| b.weight != 0.0 || b.width != 0.0);
            let more = match steady && cut {
                true => made_up(&self.bits[on.clone()], own),
                false => 0.0,
            };
            let mut order: Vec<usize> = on.clone().collect();
            order.sort_by(|a, b| out[*a].mid[0].total_cmp(&out[*b].mid[0]));
            let (mut shift, mut end) = (0.0, None);
            let mut gaps = Gaps {
                last: None,
                before: 0.0,
                most: 0.0,
            };
            for &i in &order {
                let (b, room) = (&mut out[i], by[i].room * by[i].word);
                let (left, right) = (b.mid[0] - b.wide / 2.0, b.mid[0] + b.wide / 2.0);
                let gap = end.map_or(0.0, |end| left - end);
                between[i] = gap;
                shift += gap * (gaps.next(b.word, room) - 1.0);
                end = Some(right);
                let was = b.wide;
                if let Some(g) = b.own.filter(|_| cut) {
                    let now = g.recut(grown(&g, &by[i], more));
                    (b.own, b.wide) = (Some(now), now.wide * b.size);
                }
                b.takes = b.wide * room;
                b.mid[0] += shift + (b.takes - was) / 2.0;
                shift += b.takes - was;
            }
            let words = order.chunk_by(|a, b| self.bits[*a].word == self.bits[*b].word);
            for word in words.filter(|w| by[w[0]].word != 1.0) {
                together(&mut out, word, &between, by);
            }
            let back = match side {
                Side::Left => 0.0,
                Side::Middle => shift / 2.0,
                Side::Right => shift,
            };
            out[on].iter_mut().for_each(|b| b.mid[0] -= back);
        }
        out
    }
}

#[cfg(test)]
#[path = "flow_tests.rs"]
mod tests;
