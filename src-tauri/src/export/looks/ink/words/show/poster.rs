use crate::export::looks::core::space::mix;
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::kit::said;
use crate::export::looks::ink::kit::{leave, style};
use crate::export::looks::ink::letters::block::{Align, Room};
use crate::export::looks::ink::pen::paint::{Paint, PAPER};
use crate::export::looks::ink::pen::write::Shade;
use crate::export::looks::ink::pen::{Edge, Pen, FILL};

const MOST: usize = 9;

pub fn tell(n: &Now) -> State {
    let e = n.c.hold(0.1, 0.9, 4.5, 5.2);
    State {
        blur: 0.014 * e,
        b: 0.72 * e,
        ..State::default()
    }
}

// The words in the middle, and above and below them their outlines again and again.
pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let [w, h] = pen.page.size;
    let room = Room {
        wide: w * 0.92,
        high: h * 0.5,
        rows: 4,
    };
    let b = pen.set(
        said(n, "text"),
        style(&n.o),
        190.0 + 130.0 * n.s,
        room,
        Align::Middle,
    );
    let Some(tone) = n.o.colour("colour").filter(|_| !b.empty()) else {
        return;
    };
    let (out, sway) = (leave(n, 4.3, 5.0), n.o.amount("sway"));
    let rows = b.lines.len();
    let step = match rows {
        1 => b.size * 0.86,
        _ => b.text.style.leap * b.size,
    };
    let many = ((h / 2.0 / step).ceil() as usize + 1).min(MOST);
    let edge = Edge {
        outer: (b.size * 0.012).max(2.0),
        inner: 0.0,
        soft: 0.0,
    };
    let free = ((w - b.wide) / 2.0 - 16.0).max(0.0);
    let mut row = |j: usize, up: bool| {
        let (far, sign) = (j as f32, if up { -1.0 } else { 1.0 });
        let p = n.c.smooth(0.25 + far * 0.09, 1.05 + far * 0.09) * out;
        let dx = (n.c.run * 1.5 - far * 0.55).sin() * (92.0 * sway).min(free) * sign;
        let (next, end) = match up {
            true => (rows - 1 - (j - 1) % rows, 0),
            false => ((j - 1) % rows, rows - 1),
        };
        let y = h / 2.0 + b.lines[end].y + sign * far * step * mix(0.2, 1.0, p);
        let paint = Paint::from(PAPER).thin(p * (0.95 - far * 0.12).max(0.12));
        let line = &b.lines[next];
        pen.some(
            &b,
            line.spots.clone(),
            w / 2.0 + dx,
            y - line.y,
            edge,
            paint,
        );
    };
    for j in 1..=many {
        row(j, true);
        row(j, false);
    }
    pen.alpha = n.c.smooth(0.25, 1.05) * out;
    pen.cast(&b, 0..b.spots.len(), w / 2.0, h / 2.0, Shade::of(tone, 1.0));
    pen.some(&b, 0..b.spots.len(), w / 2.0, h / 2.0, FILL, tone);
}
