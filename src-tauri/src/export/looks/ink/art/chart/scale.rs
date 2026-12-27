use super::kit::{step, Label, Sheet};
use crate::edit::art::part::chart::Chart;
use crate::edit::words::ink::Side;
use crate::export::looks::core::space::P2;
use crate::export::looks::ink::pen::Pen;

// The lowest and the highest number of a scale. Fields stand on zero; lines may start above it when all of
// their numbers are far away from it.
pub fn ends(s: &Sheet, columns: usize) -> [f32; 2] {
    let all = || {
        s.rows
            .iter()
            .flat_map(|r| (0..columns.min(r.columns())).map(|c| r.at(c)))
    };
    let mark = s.plot.mark.as_ref().map(|m| m.value);
    let hi = all().chain(mark).fold(f32::MIN, f32::max);
    let lo = all().chain(mark).fold(f32::MAX, f32::min);
    let near = s.plot.kind == Chart::Area || lo < (hi - lo) * 1.5;
    let by = step((hi - if near { lo.min(0.0) } else { lo }).max(1e-6), 4.0);
    let lo = if near {
        (lo.min(0.0) / by).floor() * by
    } else {
        (lo / by).floor() * by
    };
    let hi = (hi / by).ceil() * by;
    let (lo, hi) = (s.plot.least.unwrap_or(lo), s.plot.most.unwrap_or(hi));
    [lo, hi.max(lo + 1e-6)]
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

pub fn scale(pen: &mut Pen, s: &Sheet, f: &Field) {
    let ([x, y, w, h], [lo, hi]) = (f.on, f.ends);
    let by = step(hi - lo, 4.0);
    let mut v = (lo / by).ceil() * by;
    let seen = (s.l.grown * 4.0).min(1.0);
    while v <= hi + by * 0.01 {
        let at = f.at(0, v)[1];
        let ground = (v - lo).abs() < by * 0.01;
        if s.plot.grid || ground {
            s.hairline(pen, [x, at], [x + w, at]);
        }
        if s.plot.grid {
            let own = Label {
                size: s.size * 0.78,
                tone: s.quiet,
                alpha: seen,
                ..s.label(s.say(v), [x - s.size * 0.5, at], Side::Right)
            };
            s.put(pen, own);
        }
        v += by;
    }
    // As many names of the periods as fit side by side, with the last one always among them.
    let names = &s.plot.columns;
    let widest = names
        .iter()
        .map(|n| s.wide(n, s.size * 0.82))
        .fold(0.0, f32::max)
        + s.size * 0.8;
    let each = (widest / (w / (f.columns - 1).max(1) as f32))
        .ceil()
        .max(1.0) as usize;
    for (i, name) in names.iter().enumerate().take(f.columns) {
        if (f.columns - 1 - i) % each != 0 {
            continue;
        }
        let own = Label {
            size: s.size * 0.82,
            tone: s.quiet,
            alpha: seen,
            ..s.label(name, [f.at(i, lo)[0], y + h + s.size * 0.95], Side::Middle)
        };
        s.put(pen, own);
    }
}
