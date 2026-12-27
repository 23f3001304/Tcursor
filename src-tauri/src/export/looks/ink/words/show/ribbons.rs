use crate::export::looks::core::space::{mix, smooth};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::kit::said;
use crate::export::looks::ink::kit::{leave, style};
use crate::export::looks::ink::letters::block::{Align, Block, Room};
use crate::export::looks::ink::letters::text::Style;
use crate::export::looks::ink::pen::paint::{on, Rgb};
use crate::export::looks::ink::pen::{Pen, FILL};

const LINE: Room = Room {
    wide: 1e6,
    high: 1e6,
    rows: 1,
};

struct Band<'a> {
    way: f32,
    tone: Rgb,
    words: &'a Block,
    shown: f32,
    y: f32,
}

pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let (one, two) = (said(n, "text"), said(n, "text2"));
    let (one, two) = match (one.is_empty(), two.is_empty()) {
        (true, true) => return,
        (true, _) => (two, two),
        (_, true) => (one, one),
        _ => (one, two),
    };
    let (Some(a), Some(b)) = (n.o.colour("colour"), n.o.colour("colour2")) else {
        return;
    };
    let high = 96.0 + 80.0 * n.s;
    let s = style(&n.o);
    let [one, two] = [one, two].map(|w| pen.set(w, s, high * 0.6, LINE, Align::Left));
    let gone = leave(n, 4.35, 5.1);
    let turn = mix(0.02, 0.30, n.o.amount("slant"));
    // Bands that hardly lean lie further apart, or the front one hides the words of the other.
    let apart = high * mix(0.56, 0.28, (n.o.amount("slant") * 2.0).min(1.0));
    let bands = [
        Band {
            way: -1.0,
            tone: b,
            words: &two,
            shown: n.c.smooth(0.45, 1.35) * gone,
            y: apart,
        },
        Band {
            way: 1.0,
            tone: a,
            words: &one,
            shown: n.c.smooth(0.2, 1.1) * gone,
            y: -apart,
        },
    ];
    for band in &bands {
        pen.apart(|p| draw(p, band, high, turn, n.c.run, s));
    }
}

// A band that has been moved or made smaller still reaches from edge to edge.
fn big(pen: &Pen) -> f32 {
    pen.at[0].hypot(pen.at[1]).clamp(0.05, 1.0)
}

fn off(pen: &Pen) -> f32 {
    let [w, h] = pen.page.size.map(|v| v / 2.0);
    let [a, b, c, d, x, y, ..] = pen.at;
    (a * w + c * h + x - w).hypot(b * w + d * h + y - h)
}

fn draw(pen: &mut Pen, b: &Band, high: f32, turn: f32, run: f32, s: Style) {
    let [w, h] = pen.page.size;
    let half = (w.hypot(h) / 2.0 + high + off(pen)) / big(pen);
    pen.shift(w / 2.0, h / 2.0 + b.y);
    pen.turn(turn * b.way);
    let to = -half + 2.0 * half * b.shown;
    let [x0, x1] = if b.way > 0.0 {
        [-half, to]
    } else {
        [-to, half]
    };
    let band = [x0, -high / 2.0, x1, high / 2.0];
    pen.shade(band, 0.0, 17.0, 10.0, 0.42 * smooth(b.shown, 0.0, 0.1));
    pen.fill(band, 0.0, b.tone);
    pen.within(band, 0.0);
    let size = b.words.size;
    let step = b.words.wide + size * 1.5;
    let mut x = -half - (run * 190.0 * b.way).rem_euclid(step);
    while x < half {
        if x + step > x0 && x < x1 {
            pen.seen(b.words, x, 0.0, FILL, on(b.tone));
            pen.glyph(
                '•',
                s,
                size,
                x + b.words.wide + size * 0.75,
                0.0,
                on(b.tone),
            );
        }
        x += step;
    }
}
