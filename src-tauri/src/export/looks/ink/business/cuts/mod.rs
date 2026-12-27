use crate::export::looks::core::space::{mix, smooth, soft};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::business::parts::up;
use crate::export::looks::ink::kit::{plain, said};
use crate::export::looks::ink::letters::block::Align;
use crate::export::looks::ink::pen::paint::{hex, on, Paint, INK, PAPER};
use crate::export::looks::ink::pen::shapes::sized;
use crate::export::looks::ink::pen::Pen;

// Both clips slide by; there are no words.
pub fn slide(n: &Now) -> State {
    State {
        p: soft(n.c.through()),
        ..State::default()
    }
}

pub fn wipe(n: &Now) -> State {
    State {
        p: n.c.through(),
        ..State::default()
    }
}

// The name stands while the panels cover the picture.
pub fn wipe_ink(pen: &mut Pen, n: &Now, st: &State) {
    let e = smooth(st.p, 0.26, 0.42) * (1.0 - smooth(st.p, 0.52, 0.66));
    let room = pen.page.room(0.6, 3);
    let b = pen.set(
        said(n, "name"),
        plain(780, -0.03, 1.08),
        170.0,
        room,
        Align::Middle,
    );
    let c = match n.o.pick("set") {
        4 => n.o.colour("colour").map_or(PAPER, on),
        0 => INK,
        _ => PAPER,
    };
    let mid = pen.page.mid();
    up(pen, &b, mid, c, |_| e);
}

// Where the line between the two takes stands: 1 shows only the first, 0 only the second.
pub fn halves(n: &Now) -> State {
    let c = &n.c;
    let there = mix(1.02, 0.5, c.smooth(0.3, 1.3));
    let back = mix(0.28, 0.74, c.smooth(2.7, 3.9));
    State {
        p: mix(there, back, c.smooth(1.9, 2.7)) * (1.0 - c.smooth(4.5, 5.3) * 1.04),
        ..State::default()
    }
}

// Each name lies on its own take: the line between them covers it and lets it go.
pub fn halves_ink(pen: &mut Pen, n: &Now, st: &State) {
    let ([w, h], e) = (pen.page.size, n.c.hold(0.9, 1.4, 4.2, 4.6));
    let stacked = n.o.is("way", "top-and-bottom");
    let edge = if pen.page.wide() { 60.0 } else { 48.0 };
    let most = if stacked { w } else { w / 2.0 } - edge - 96.0;
    let style = plain(640, -0.012, 1.16);
    let cut = if stacked { h } else { w } * st.p;
    for (i, key) in ["a", "b"].into_iter().enumerate() {
        let b = pen.lines(said(n, key), style, 36.0, most, Align::Left);
        if b.empty() {
            continue;
        }
        let (wide, high) = (b.wide + 56.0, b.high + 30.0);
        let (x, y, own) = match (i, stacked) {
            (0, true) => (edge, edge, [0.0, 0.0, w, cut]),
            (0, false) => (edge, edge, [0.0, 0.0, cut, h]),
            (_, true) => (edge, h - edge - high, [0.0, cut, w, h]),
            _ => (w - edge - wide, edge, [cut, 0.0, w, h]),
        };
        pen.apart(|pen| {
            pen.alpha = e;
            pen.within(own, 0.0);
            let at = sized(x, y, wide, high);
            pen.shade(at, 36.0, 24.0, 18.0, 0.2);
            pen.fill(at, 36.0, Paint::from(hex(0x0e182c)).thin(0.88));
            pen.write(&b, x + 28.0, y + high / 2.0, PAPER);
        });
    }
}
