use super::{sign, SIGNS};
use crate::export::looks::core::space::{clamp01, mix};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::kit::said;
use crate::export::looks::ink::kit::{dusk, leave, style};
use crate::export::looks::ink::letters::block::Align;
use crate::export::looks::ink::pen::paint::PAPER;
use crate::export::looks::ink::pen::write::Shade;
use crate::export::looks::ink::pen::{Pen, FILL};
use std::ops::Range;

pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let s = style(&n.o);
    let room = pen.page.room(0.7, 8);
    let b = pen.set(said(n, "text"), s, 120.0 + 100.0 * n.s, room, Align::Middle);
    pen.stock(SIGNS, s, b.size);
    let Some(tone) = n.o.colour("colour").filter(|_| !b.empty()) else {
        return;
    };
    let place = n.o.pick("place");
    let (x, y) = (pen.page.mid()[0], pen.page.stand(place, b.high));
    let run = (n.c.t - 0.4) / mix(2.0, 0.8, n.o.amount("speed"));
    let out = leave(n, 4.5, 5.0);
    dusk(pen, place, b.high, n.c.smooth(0.2, 0.8) * out);
    let (all, flicker) = (b.spots.len(), (n.c.run * 22.0) as usize);
    let fits = s.track.mul_add(1.0, 0.72) * b.size;
    let of = |i: usize| {
        let stop = 0.25 + 0.75 * i as f32 / all as f32;
        let seen = clamp01((run - stop * 0.35) * 6.0) * (out * 2.0).min(1.0);
        (seen, run >= stop && out > 0.98)
    };
    let parts = b.units();
    // Letters that hang together are one again as soon as all of them are found.
    let whole = |on: &Range<usize>| on.len() > 1 && on.clone().all(|i| of(i).1);
    for on in &parts {
        let each = if whole(on) { on.len() } else { 1 };
        for i in on.clone().step_by(each) {
            let (seen, done) = of(i);
            let shade = Shade::of(if done { PAPER } else { tone }, 0.85 * seen);
            pen.cast(&b, i..i + each, x, y, shade);
        }
    }
    for on in &parts {
        let each = if whole(on) { on.len() } else { 1 };
        for i in on.clone().step_by(each) {
            let (seen, done) = of(i);
            let spot = b.spots[i];
            pen.alpha = seen;
            if done {
                pen.some(&b, i..i + each, x, y, FILL, PAPER);
            } else if seen > 0.0 {
                // A narrow letter gets a sign that is not much wider than itself.
                let size = b.size * (0.55 + 0.45 * spot.wide / fits).min(1.0);
                pen.glyph(sign(i, flicker), s, size, x + spot.mid(), y + spot.y, tone);
            }
        }
    }
}
