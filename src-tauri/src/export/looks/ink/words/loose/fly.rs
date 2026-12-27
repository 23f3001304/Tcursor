use crate::export::looks::core::space::{clamp01, smooth};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::kit::said;
use crate::export::looks::ink::kit::{dusk, leave, rnd, style};
use crate::export::looks::ink::letters::block::Align;
use crate::export::looks::ink::pen::paint::PAPER;
use crate::export::looks::ink::pen::write::Shade;
use crate::export::looks::ink::pen::{Pen, FILL};
use std::f32::consts::TAU;

pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let room = pen.page.room(0.72, 7);
    let b = pen.set(
        said(n, "text"),
        style(&n.o),
        170.0 + 130.0 * n.s,
        room,
        Align::Middle,
    );
    let Some(tone) = n.o.colour("colour") else {
        return;
    };
    let (place, two) = (n.o.pick("place"), n.o.is("two", "two"));
    let (x, y) = (pen.page.mid()[0], pen.page.stand(place, b.high));
    dusk(
        pen,
        place,
        b.high,
        n.c.smooth(0.3, 1.0) * leave(n, 4.3, 5.0),
    );
    // Loose letters start beyond the edge of the page, whatever its shape.
    let half = pen.page.size[0].hypot(pen.page.size[1]) / 2.0;
    let parts = b.units();
    for shadow in [true, false] {
        for (i, on) in parts.iter().enumerate() {
            let d = rnd(i, 3.0) * 0.5;
            let inn = 1.0 - (1.0 - clamp01((n.c.t - 0.25 - d) / 1.15)).powi(4);
            let q = (1.0 - inn).max(smooth(n.c.t, 4.3 + d * 0.4, 5.05 + d * 0.4));
            let a = rnd(i, 5.0) * TAU;
            let far = half * (0.82 + 0.54 * rnd(i, 6.0)) * q;
            let k = (1.0 + q * (rnd(i, 7.0) * 3.2 - 0.6)).max(0.1);
            let c = if two && i % 2 == 0 { PAPER } else { tone };
            pen.apart(|pen| {
                pen.alpha = clamp01((1.0 - q) * 3.0);
                let [mx, my] = b.mid(on);
                let [mx, my] = [x + mx, y + my];
                pen.shift(mx + a.cos() * far, my + a.sin() * far * 0.7);
                pen.turn(q * (rnd(i, 8.0) - 0.5) * 7.0);
                pen.scale(k, k);
                if shadow {
                    pen.shade_letter(&b, on, Shade::of(c, 1.0));
                } else {
                    pen.letter(&b, on, FILL, c);
                }
            });
        }
    }
}
