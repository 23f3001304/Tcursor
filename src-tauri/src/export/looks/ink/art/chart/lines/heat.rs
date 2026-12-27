use super::super::kit::{Label, Sheet, GAP};
use crate::edit::words::ink::Side;
use crate::export::looks::core::space::mix;
use crate::export::looks::ink::pen::Pen;

// A field for every number, in one colour that gets stronger with it.
pub fn heat(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    let (n, columns) = (
        s.rows.len(),
        s.rows.iter().map(|r| r.columns()).max().unwrap_or(1),
    );
    let names = s.names(0.3);
    let left = if names > 0.0 {
        names + s.size * 0.6
    } else {
        0.0
    };
    let head = if s.plot.columns.is_empty() {
        0.0
    } else {
        s.size * 1.5
    };
    let (cw, ch) = ((w - left) / columns as f32, (h - head) / n as f32);
    let all = || s.rows.iter().flat_map(|r| (0..columns).map(|c| r.at(c)));
    let lo = s.plot.least.unwrap_or(all().fold(f32::MAX, f32::min));
    let hi = s
        .plot
        .most
        .unwrap_or(all().fold(f32::MIN, f32::max))
        .max(lo + 1e-6);
    let (from, to) = (s.l.ink("card"), s.l.ink("accent"));
    let seen = (s.l.grown * 4.0).min(1.0);
    let small = s.size.min(cw * 0.4);
    let each = (s
        .plot
        .columns
        .iter()
        .map(|c| s.wide(c, small))
        .fold(0.0, f32::max)
        * 1.15
        / cw)
        .ceil()
        .max(1.0);
    for (c, name) in s
        .plot
        .columns
        .iter()
        .enumerate()
        .take(columns)
        .step_by(each as usize)
    {
        let own = Label {
            size: small,
            tone: s.quiet,
            alpha: seen,
            ..s.label(
                name,
                [x + left + cw * (c as f32 + 0.5), y + s.size * 0.6],
                Side::Middle,
            )
        };
        s.put(pen, own);
    }
    let gap = GAP.min(cw.min(ch) * 0.12);
    let round = (cw.min(ch) * 0.14).min(10.0);
    for (i, r) in s.rows.iter().enumerate() {
        let mid = y + head + ch * (i as f32 + 0.5);
        if names > 0.0 {
            let own = Label {
                tone: s.word(r),
                alpha: seen,
                wide: Some(names + 1.0),
                ..s.label(&r.name, [x + names, mid], Side::Right)
            };
            s.put(pen, own);
        }
        for c in 0..columns {
            let q = s.grown(i + c, n + columns - 1);
            let much = ((r.at(c) - lo) / (hi - lo)).clamp(0.0, 1.0);
            let tone = [0, 1, 2].map(|k| mix(from[k], to[k], 0.1 + 0.9 * much));
            let at = [x + left + cw * c as f32, mid - ch / 2.0];
            let on = [
                at[0] + gap / 2.0,
                at[1] + gap / 2.0,
                at[0] + cw - gap / 2.0,
                at[1] + ch - gap / 2.0,
            ];
            let was = pen.alpha;
            pen.alpha *= q;
            pen.fill(on, round, tone);
            let text = s.say(r.at(c));
            let size = s.size.min(ch * 0.5);
            if s.plot.numbers && s.wide(&text, size) + size * 0.5 < cw && ch > size * 1.3 {
                let own = Label {
                    size,
                    tone: s.upon(tone),
                    ..s.label(&text, [at[0] + cw / 2.0, mid], Side::Middle)
                };
                s.put(pen, own);
            }
            pen.alpha = was;
        }
    }
}
