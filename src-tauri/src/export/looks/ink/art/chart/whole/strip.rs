use super::super::kit::Sheet;
use super::labels::{high, label, wide_of};
use super::shares;
use crate::edit::words::ink::Side;
use crate::export::looks::ink::pen::paint::Paint;
use crate::export::looks::ink::pen::Pen;

// One bar that is the whole, cut into its parts. Over the beginning of each part stand its number and its name.
pub fn strip(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    let all = shares(s);
    let q = s.grown(0, 1);
    let over = if s.plot.names || s.plot.numbers {
        high(s) + s.size * 0.5
    } else {
        0.0
    };
    let tall = (h - over).max(1.0) * s.plot.thick.unwrap_or(1.0).clamp(0.05, 1.0);
    let top = y + over;
    let starts: Vec<f32> = all
        .iter()
        .scan(x, |at, share| Some(std::mem::replace(at, *at + w * share)))
        .collect();
    // From the right: a label that is longer than its part pushes the ones before it to the left.
    let mut lefts = starts.clone();
    let air = s.size * 0.6;
    let mut free = x + w + air;
    for (i, left) in lefts.iter_mut().enumerate().rev() {
        let wide = wide_of(s, i);
        *left = left.min(free - air - wide).max(x);
        free = *left;
    }
    for (i, (share, from)) in all.iter().zip(&starts).enumerate() {
        // The whole bar opens from the left, so a part begins when the one before it is full.
        let to = (from + w * share).min(x + w * q);
        let c = s.own(i);
        let gap = if i + 1 == all.len() { 0.0 } else { 2.0 };
        if to - from > gap {
            pen.fill([*from, top, to - gap, top + tall], 0.0, c);
        }
        let seen = ((q * 1.2 - (from - x) / w) * 5.0).clamp(0.0, 1.0);
        if over <= 0.0 || seen <= 0.0 {
            continue;
        }
        let was = pen.alpha;
        pen.alpha *= seen;
        let low = y + high(s) + s.size * 0.12;
        let way = [[lefts[i] + 1.0, low], [from + 1.0, top - 2.0]];
        pen.line(&way, 1.6, Paint::from(s.quiet).thin(0.8));
        let room = x + w - lefts[i];
        label(pen, s, i, [lefts[i], y + high(s) / 2.0], Side::Left, room);
        pen.alpha = was;
    }
}
