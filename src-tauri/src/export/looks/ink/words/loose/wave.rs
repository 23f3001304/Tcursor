use crate::export::looks::core::space::{clamp01, over, smooth};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::kit::said;
use crate::export::looks::ink::kit::{beat, dusk, leave, style};
use crate::export::looks::ink::letters::block::Align;
use crate::export::looks::ink::letters::text::Style;
use crate::export::looks::ink::pen::paint::{Paint, PAPER};
use crate::export::looks::ink::pen::write::{Emoji, Shade};
use crate::export::looks::ink::pen::{Pen, FILL};

pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let high = n.o.amount("high");
    let s = style(&n.o);
    let s = Style {
        leap: s.leap + 0.3 * high,
        ..s
    };
    let room = pen.page.room(0.7, 7);
    let b = pen.set(said(n, "text"), s, 150.0 + 120.0 * n.s, room, Align::Middle);
    let Some(tone) = n.o.colour("colour") else {
        return;
    };
    let (z, parts, place) = (b.size, b.units(), n.o.pick("place"));
    let (x, y) = (pen.page.mid()[0], pen.page.stand(place, b.high));
    dusk(
        pen,
        place,
        b.high,
        n.c.smooth(0.2, 0.8) * leave(n, 4.4, 5.1),
    );
    let (inn, out) = (beat(0.045, parts.len(), 0.8), beat(0.02, parts.len(), 0.35));
    for shadow in [true, false] {
        for (i, on) in parts.iter().enumerate() {
            let (d, [mx, my]) = (i as f32, b.mid(on));
            let p = over(smooth(n.c.t, 0.3 + d * inn, 0.95 + d * inn), 2.0);
            let p = p * leave(n, 4.35 + d * out, 4.85 + d * out);
            let q = n.c.run * 3.4 - d * 0.55;
            pen.apart(|pen| {
                pen.alpha = clamp01(p * 1.6);
                let lift = q.sin() * z * 0.30 * high;
                pen.shift(x + mx, y + my + lift + (1.0 - p) * 160.0);
                pen.turn(q.cos() * 0.16 * high);
                if shadow {
                    return pen.shade_letter(&b, on, Shade::of(tone, 1.0));
                }
                pen.letter(&b, on, FILL, tone);
                pen.emoji = Emoji::Skip;
                pen.letter(&b, on, FILL, Paint::from(PAPER).thin((q.sin() + 1.0) / 2.0));
            });
        }
    }
}
