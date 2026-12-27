use super::{Bit, Set};
use crate::edit::words::ink::Side;
use crate::export::looks::ink::letters::fonts::cut::{Axes, WIDTH};
use crate::export::looks::ink::letters::fonts::Glyph;

// What a letter's weight and width are changed by.
pub type Grown = [f32; 2];

fn grown(g: &Glyph, [weight, width]: Grown) -> Axes {
    let a = g.cut.axes();
    Axes {
        weight: a.weight + weight,
        width: a.width + width,
        ..a
    }
    .within()
}

// How much wider all letters of a line have to be drawn for it to stay as long as it was.
fn made_up(bits: &[Bit], by: &[Grown]) -> f32 {
    let long = |more: f32| {
        let one = |(b, by): (&Bit, &Grown)| {
            let g = b.own?;
            Some(g.wide_in(grown(&g, [by[0], by[1] + more])) * b.size)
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

impl Set {
    // The letters with these weights and widths, each line set anew around them. With `steady` it stays as long
    // as it is.
    pub fn grown(&self, by: &[Grown], side: Side, steady: bool) -> Vec<Bit> {
        let mut out = self.bits.clone();
        for row in &self.rows {
            let on = row.bits.clone();
            let own = &by[on.clone()];
            if own.iter().all(|b| *b == [0.0; 2]) {
                continue;
            }
            let more = match steady {
                true => made_up(&self.bits[on.clone()], own),
                false => 0.0,
            };
            let mut order: Vec<usize> = on.clone().collect();
            order.sort_by(|a, b| out[*a].mid[0].total_cmp(&out[*b].mid[0]));
            let mut shift = 0.0;
            for i in order {
                let b = &mut out[i];
                if let Some(g) = b.own {
                    let now = g.recut(grown(&g, [by[i][0], by[i][1] + more]));
                    let wide = now.wide * b.size;
                    b.mid[0] += shift + (wide - b.wide) / 2.0;
                    shift += wide - b.wide;
                    (b.own, b.wide) = (Some(now), wide);
                } else {
                    b.mid[0] += shift;
                }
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
