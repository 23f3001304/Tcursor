use super::kit::{above, rungs, step, Sheet, SMALL};
use crate::edit::art::part::chart::Chart;
use crate::edit::words::ink::Side;
use crate::export::looks::core::space::P2;
use crate::export::looks::ink::pen::Pen;

// Whether lines stand on zero, or start above it because all of their numbers are far away from it. They do so
// sooner when a scale beside them says where it starts.
fn from_zero(lo: f32, hi: f32, shown: bool) -> bool {
    lo < (hi - lo) * if shown { 0.6 } else { 1.5 }
}

// The lowest and the highest number of a scale. Fields always stand on zero.
pub fn ends(s: &Sheet, columns: usize) -> [f32; 2] {
    let all = || {
        s.rows
            .iter()
            .flat_map(|r| (0..columns.min(r.columns())).map(|c| r.at(c)))
    };
    let mark = s.plot.mark.as_ref().map(|m| m.value);
    let hi = all().chain(mark).fold(f32::MIN, f32::max);
    let lo = all().chain(mark).fold(f32::MAX, f32::min);
    let near = s.plot.kind == Chart::Area || from_zero(lo, hi, s.plot.grid);
    let by = step((hi - if near { lo.min(0.0) } else { lo }).max(1e-6), 4.0);
    let lo = if near {
        (lo.min(0.0) / by).floor() * by
    } else {
        (lo / by).floor() * by
    };
    let hi = (hi / by).ceil() * by;
    let (lo, hi) = (s.plot.least.unwrap_or(lo), s.plot.most.unwrap_or(hi));
    [lo, above(lo, hi)]
}

// Heights as near to the wanted ones as they can be with this much room between them.
pub fn apart(at: &mut [f32], room: f32, top: f32, low: f32) {
    let mut order: Vec<usize> = (0..at.len()).collect();
    order.sort_by(|a, b| at[*a].total_cmp(&at[*b]));
    for _ in 0..40 {
        for w in order.windows(2) {
            let near = room - (at[w[1]] - at[w[0]]);
            if near > 0.0 {
                at[w[0]] -= near / 2.0;
                at[w[1]] += near / 2.0;
            }
        }
        at.iter_mut().for_each(|v| *v = v.max(top).min(low));
    }
}

pub struct Field {
    pub on: [f32; 4],
    pub ends: [f32; 2],
    pub columns: usize,
}

impl Field {
    pub fn at(&self, c: usize, v: f32) -> P2 {
        let [x, y, w, h] = self.on;
        let across = c as f32 / (self.columns - 1).max(1) as f32;
        let [lo, hi] = self.ends;
        [x + w * across, y + h * (1.0 - (v - lo) / (hi - lo))]
    }
}

// The room for the numbers of a scale on its left.
pub fn left(s: &Sheet, ends: [f32; 2]) -> f32 {
    if !s.plot.grid {
        return 0.0;
    }
    let by = step(ends[1] - ends[0], 4.0);
    let wide = |v: f32| s.wide(&s.rung(v, by), s.size * SMALL);
    wide(ends[0]).max(wide(ends[1])) + s.size * 0.6
}

// Fine lines with their numbers, the line things stand on, and the periods under it, each with a short mark.
pub fn scale(pen: &mut Pen, s: &Sheet, f: &Field) {
    let ([x, y, w, h], [lo, hi]) = (f.on, f.ends);
    let by = step(hi - lo, 4.0);
    for v in rungs(lo, hi, by) {
        let at = f.at(0, v)[1];
        if (v - lo).abs() < by * 0.01 {
            s.ground(pen, [x, at], [x + w, at]);
        } else if s.plot.grid {
            s.hairline(pen, [x, at], [x + w, at]);
        }
        if s.plot.grid {
            s.put(
                pen,
                s.small(s.rung(v, by), [x - s.size * 0.5, at], Side::Right),
            );
        }
    }
    // As many names of the periods as fit side by side, with the last one always among them.
    let names = &s.plot.columns;
    let widest = names.iter().map(|n| s.wide(n, s.size * SMALL));
    let widest = widest.fold(0.0, f32::max) + s.size * 0.7;
    let one = w / (f.columns - 1).max(1) as f32;
    let each = (widest / one).ceil().max(1.0) as usize;
    let low = y + h;
    for (i, name) in names.iter().enumerate().take(f.columns) {
        let at = f.at(i, lo)[0];
        if (f.columns - 1 - i) % each == 0 {
            s.hairline(pen, [at, low], [at, low + s.size * 0.3]);
            s.put(pen, s.small(name, [at, low + s.size * 0.86], Side::Middle));
        }
    }
}

#[cfg(test)]
#[path = "scale_tests.rs"]
mod tests;
