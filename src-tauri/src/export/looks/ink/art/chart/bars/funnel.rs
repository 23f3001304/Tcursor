use super::super::kit::{Label, Sheet};
use crate::edit::words::ink::Side;
use crate::export::looks::ink::art::draw::words::number;
use crate::export::looks::ink::pen::Pen;

// Steps that get narrower, with how many are left from one to the next.
pub fn funnel(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    let n = s.rows.len();
    let slot = h / n as f32;
    let names = s.names(0.3);
    let air = if names > 0.0 { s.size * 0.8 } else { 0.0 };
    let wide = (w - names - air).max(1.0);
    let mid = x + names + air + wide / 2.0;
    let most = s.most();
    let high = slot * s.plot.thick.unwrap_or(0.74).clamp(0.1, 1.0);
    for (i, r) in s.rows.iter().enumerate() {
        let (q, on) = (s.grown(i, n), y + slot * (i as f32 + 0.5));
        let seen = (q * 4.0).min(1.0);
        let own = (wide * (r.value / most).clamp(0.0, 1.0) * q).max(6.0);
        let c = s.tone(r);
        let round = (high * 0.2).min(14.0);
        pen.fill(
            [
                mid - own / 2.0,
                on - high / 2.0,
                mid + own / 2.0,
                on + high / 2.0,
            ],
            round,
            c,
        );
        if names > 0.0 {
            let own = Label {
                tone: s.word(r),
                alpha: seen,
                wide: Some(names + 1.0),
                ..s.label(&r.name, [x + names, on], Side::Right)
            };
            s.put(pen, own);
        }
        // What stands to the right of the bar begins here.
        let mut next = mid + own / 2.0 + s.size * 0.5;
        if s.plot.numbers {
            let text = s.say(r.value * q);
            let fits = s.wide(&text, s.size) + s.size < own;
            let (at, side, tone) = match fits {
                true => ([mid, on], Side::Middle, s.upon(c)),
                false => ([next, on], Side::Left, s.word(r)),
            };
            next += if fits {
                0.0
            } else {
                s.wide(&text, s.size) + s.size * 0.5
            };
            let own = Label {
                tone,
                alpha: seen,
                weight: 700,
                ..s.label(&text, at, side)
            };
            s.put(pen, own);
        }
        let was = i
            .checked_sub(1)
            .map(|j| s.rows[j].value)
            .filter(|v| *v > 0.0);
        if let Some(was) = was {
            let text = format!("{}% of them", number(r.value / was * 100.0, 0));
            let own = Label {
                size: s.size * 0.82,
                tone: s.quiet,
                alpha: seen,
                ..s.label(&text, [next, on], Side::Left)
            };
            s.put(pen, own);
        }
    }
}
