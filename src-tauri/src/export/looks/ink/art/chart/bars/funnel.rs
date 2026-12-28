use super::super::kit::{Label, Sheet, SMALL};
use crate::edit::words::ink::Side;
use crate::export::looks::ink::art::draw::words::number;
use crate::export::looks::ink::pen::paint::Paint;
use crate::export::looks::ink::pen::Pen;

// How strong the field is that leads from one step to the next.
const LEADS: f32 = 0.2;

// Steps that get narrower, with how many are left from one to the next. All of them hang from one middle.
pub fn funnel(pen: &mut Pen, s: &Sheet) {
    let [x, y, w, h] = s.at;
    let n = s.rows.len();
    let thick = s.plot.thick.unwrap_or(0.56).clamp(0.1, 1.0);
    // The last step has no field under it, so the first and the last one touch the ends of the box.
    let slot = h / (n as f32 - 1.0 + thick);
    let high = slot * thick;
    let names = s.names(0.3);
    let air = if names > 0.0 { s.size * 0.9 } else { 0.0 };
    let big = (high * 0.62).clamp(s.size, s.size * 1.7);
    let most = s.most();
    // Beside the steps there is room for how many go on.
    let aside = if n > 1 {
        s.wide("100% go on", s.size * SMALL) + s.size * 0.5
    } else {
        0.0
    };
    let wide = (w - names - air - aside).max(1.0);
    let mid = x + names + air + wide / 2.0;
    let half = |i: usize| (wide * (s.rows[i].value / most).clamp(0.0, 1.0) / 2.0).max(1.5);
    for (i, r) in s.rows.iter().enumerate() {
        let (q, top) = (s.grown(i, n), y + slot * i as f32);
        let (seen, own, on) = ((q * 4.0).min(1.0), half(i) * q, top + high / 2.0);
        if i + 1 < n {
            let (next, late) = (half(i + 1), s.grown(i + 1, n));
            let c = Paint::from(s.l.ink("accent")).thin(LEADS * late.min(q));
            let (from, to) = (top + high, top + slot);
            let left = [[mid - own, from], [mid - next, to]];
            pen.strip(&left, &[[mid + own, from], [mid + next, to]], c);
        }
        s.bar(pen, [mid - own, top, mid + own, top + high], 0, s.tone(r));
        if names > 0.0 {
            let name = Label {
                tone: s.word(r),
                alpha: seen,
                wide: Some(names + 1.0),
                ..s.label(&r.name, [x, on], Side::Left)
            };
            s.put(pen, name);
        }
        if s.plot.numbers {
            let text = s.say(r.value * q);
            let fits = s.wide(&s.say(r.value), big) + s.size < half(i) * 2.0;
            let (at, side, tone) = match fits {
                true => ([mid, on], Side::Middle, s.upon(s.tone(r))),
                false => ([mid + own + s.size * 0.5, on], Side::Left, s.word(r)),
            };
            let own = Label {
                size: big,
                tone,
                alpha: seen,
                weight: 620,
                ..s.label(&text, at, side)
            };
            s.put(pen, own);
        }
        let was = i.checked_sub(1).map(|j| s.rows[j].value);
        if let Some(was) = was.filter(|v| *v > 0.0) {
            let text = format!("{}% go on", number(r.value / was * 100.0, 0));
            let between = top - (slot - high) / 2.0;
            let beside = half(i - 1) + s.size * 0.5;
            let own = Label {
                alpha: seen,
                ..s.small(&text, [mid + beside, between], Side::Left)
            };
            s.put(pen, own);
        }
    }
}
