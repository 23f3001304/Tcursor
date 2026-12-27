use super::super::kit::{Label, Sheet, GAP};
use super::shares;
use crate::edit::words::ink::Side;
use crate::export::looks::ink::pen::Pen;

// One bar that is the whole, cut into its parts. What fits stands in its part, everything else over it.
pub fn strip(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    let all = shares(s);
    let q = s.grown(0, 1);
    let names = if s.plot.names { s.size * 2.2 } else { 0.0 };
    let high = (h - names).max(1.0) * s.plot.thick.unwrap_or(1.0).clamp(0.1, 1.0);
    let (top, round) = (y + names, (high * 0.16).min(16.0));
    let mut at = x;
    pen.apart(|pen| {
        pen.also([x, top, x + w * q, top + high], round);
        for (i, share) in all.iter().enumerate() {
            let to = at + w * share;
            let gap = if i + 1 == all.len() {
                0.0
            } else {
                GAP.min((to - at) * 0.4)
            };
            let c = s.own(i);
            pen.fill([at, top, to - gap, top + high], 0.0, c);
            let text = s.say(s.rows[i].value);
            let size = (high * 0.5).min(s.size * 1.5);
            if s.plot.numbers && s.wide(&text, size) + size * 0.6 < to - at {
                let own = Label {
                    size,
                    tone: s.upon(c),
                    weight: 750,
                    ..s.label(
                        &text,
                        [(at + to - gap) / 2.0, top + high / 2.0],
                        Side::Middle,
                    )
                };
                s.put(pen, own);
            }
            at = to;
        }
    });
    if names <= 0.0 {
        return;
    }
    let mut at = x;
    let mut free = x;
    for (i, share) in all.iter().enumerate() {
        let own = w * share;
        let size = s.size * 0.86;
        let side = size * 0.62;
        let wide = s.wide(&s.rows[i].name, size) + side * 1.5;
        // A name that is longer than its part moves on, and the last one ends with the bar.
        let left = at.max(free).min(x + w - wide);
        let seen = ((q * 1.2 - (at - x) / w) * 5.0).clamp(0.0, 1.0);
        let was = pen.alpha;
        pen.alpha *= seen;
        let mid = y + size * 0.7;
        pen.fill(
            [left, mid - side / 2.0, left + side, mid + side / 2.0],
            side * 0.25,
            s.own(i),
        );
        let name = Label {
            size,
            tone: s.word(s.rows[i]),
            ..s.label(&s.rows[i].name, [left + side * 1.5, mid], Side::Left)
        };
        s.put(pen, name);
        pen.alpha = was;
        free = left + wide + size;
        at += own;
    }
}
