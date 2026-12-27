use crate::export::looks::core::space::{mix, smooth};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::kit::said;
use crate::export::looks::ink::kit::{beat, dusk, leave, real, style};
use crate::export::looks::ink::letters::block::Align;
use crate::export::looks::ink::pen::paint::PAPER;
use crate::export::looks::ink::pen::write::Shade;
use crate::export::looks::ink::pen::{Pen, FILL};

pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let room = pen.page.room(0.72, 9);
    let b = pen.set(
        said(n, "text"),
        style(&n.o),
        96.0 + 90.0 * n.s,
        room,
        Align::Middle,
    );
    let (place, z) = (n.o.pick("place"), b.size);
    let (now, spare) = real(&n.c);
    let (x, y) = (pen.page.mid()[0], pen.page.stand(place, b.high));
    dusk(
        pen,
        place,
        b.high,
        n.c.smooth(0.2, 0.8) * leave(n, 4.4, 5.1),
    );
    let all = b.text.words.iter().filter(|w| !w.tied).count();
    let [up, down] = [b.reach(0.66)[0], b.reach(0.62)[1]];
    let step = beat(0.13 + 0.02 * spare.min(6.0), all, 1.6 + spare * 0.45);
    let quick = 0.3 / all.max(1) as f32;
    let accent = n.o.colour("colour").filter(|_| n.o.is("last", "in-colour"));
    for shadow in [true, false] {
        for line in &b.lines {
            for word in line.words.clone() {
                let turn = b.text.turn(word);
                let d = turn as f32;
                let gone = leave(n, 4.4 + (d * quick).min(0.3), 4.85 + (d * quick).min(0.3));
                let p = smooth(now, 0.4 + d * step, 1.1 + d * step) * gone;
                let on = b.word(line, word);
                let [x0, x1] = b.span(on.clone());
                let (mx, my) = (x + (x0 + x1) / 2.0, y + line.y);
                let tone = accent.filter(|_| turn + 1 == all).unwrap_or(PAPER);
                let way = n.o.pick("way");
                pen.apart(|pen| {
                    pen.alpha = (p * 2.0).min(1.0);
                    pen.shift(mx, my);
                    let to = [-(x0 + x1) / 2.0, -line.y];
                    if shadow {
                        pen.alpha = if way == 0 { p * p * p } else { pen.alpha };
                    } else if way == 0 {
                        let half = (x1 - x0) / 2.0 + z * 0.1;
                        pen.within([-half, -up, half, down], 0.0);
                    }
                    match way {
                        0 if shadow => {}
                        0 => pen.shift(0.0, (1.0 - p) * z * 1.3),
                        1 => pen.scale(mix(1.7, 1.0, p), mix(1.7, 1.0, p)),
                        _ => {
                            pen.shift(0.0, (1.0 - p) * -90.0);
                            pen.turn((1.0 - p) * 0.25);
                        }
                    }
                    if shadow {
                        pen.cast(&b, on, to[0], to[1], Shade::of(tone, 1.0));
                    } else {
                        pen.some(&b, on, to[0], to[1], FILL, tone);
                    }
                });
            }
        }
    }
}
