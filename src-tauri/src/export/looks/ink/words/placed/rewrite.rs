use crate::export::looks::core::space::{clamp01, mix, over, smooth, P2};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::kit::said;
use crate::export::looks::ink::kit::{beat, dusk, leave, style};
use crate::export::looks::ink::letters::block::{Align, Block, Line};
use crate::export::looks::ink::pen::paint::{Rgb, PAPER};
use crate::export::looks::ink::pen::write::Shade;
use crate::export::looks::ink::pen::{Pen, FILL};

// How small the old words get when they make room.
const SMALL: f32 = 0.62;

pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let s = style(&n.o);
    let old = pen.page.room(0.34, 4);
    let old = pen.set(said(n, "text"), s, 120.0 + 90.0 * n.s, old, Align::Middle);
    let new = pen.page.room(0.42, 4);
    let new = pen.set(said(n, "text2"), s, 150.0 + 110.0 * n.s, new, Align::Middle);
    let Some(tone) = n.o.colour("colour") else {
        return;
    };
    let gap = if old.empty() || new.empty() {
        0.0
    } else {
        14.0 + old.stands_out()[1] * SMALL + new.stands_out()[0]
    };
    let all = old.high * SMALL + gap + new.high;
    let (place, x) = (n.o.pick("place"), pen.page.mid()[0]);
    let y = pen.page.stand(place, all);
    let e = leave(n, 4.5, 5.0);
    dusk(pen, place, all, n.c.smooth(0.2, 0.8) * e);
    let there = [y, y - all / 2.0 + old.high * SMALL / 2.0];
    let there = if new.empty() { [y; 2] } else { there };
    let away = if new.empty() {
        0.0
    } else {
        n.c.smooth(1.9, 2.6)
    };
    let (p, k) = (n.c.smooth(0.3, 0.9), mix(1.0, SMALL, away));
    pen.apart(|pen| {
        pen.alpha = p * e * mix(1.0, 0.66, away);
        pen.shift(x, mix(there[0], there[1], away));
        pen.scale(k, k);
        let y = (1.0 - p) * 60.0;
        pen.cast(&old, 0..old.spots.len(), 0.0, y, Shade::of(PAPER, 1.0));
        pen.write(&old, 0.0, y, PAPER);
        let long = 0.6 / old.lines.len().max(1) as f32;
        for (i, line) in old.lines.iter().enumerate() {
            let from = 1.2 + long * i as f32;
            let q = n.c.smooth(from, from + long);
            strike(pen, &old, line, q, tone);
        }
    });
    let y = y + all / 2.0 - new.high / 2.0;
    let parts = new.units();
    let step = beat(0.035, parts.len(), 0.5);
    for shadow in [true, false] {
        for (i, on) in parts.iter().enumerate() {
            let ([mx, my], from) = (new.mid(on), 2.15 + i as f32 * step);
            let v = over(smooth(n.c.t, from, from + 0.6), 1.8);
            pen.apart(|pen| {
                pen.alpha = clamp01(v * 1.5) * e;
                pen.shift(x + mx, y + my + (1.0 - v) * new.size * 0.7);
                if shadow {
                    pen.shade_letter(&new, on, Shade::of(tone, 1.0));
                } else {
                    pen.letter(&new, on, FILL, tone);
                }
            });
        }
    }
}

// A quick, slightly wavy line through a line of words, in the direction in which they are read.
fn strike(pen: &mut Pen, b: &Block, line: &Line, q: f32, tone: Rgb) {
    let (last, z) = (30.0 * q, b.size);
    if q <= 0.0 || line.wide <= 0.0 {
        return;
    }
    let at = |i: f32| -> P2 {
        let way = if b.text.back { 30.0 - i } else { i };
        let x = line.x - 20.0 + (line.wide + 40.0) * way / 30.0;
        [
            x,
            line.y + z * 0.03 + (i * 0.55).sin() * z * 0.035 - i * 0.3,
        ]
    };
    let mut points: Vec<P2> = (0..=last as usize).map(|i| at(i as f32)).collect();
    points.push(at(last));
    pen.line(&points, z * 0.1, tone);
}
