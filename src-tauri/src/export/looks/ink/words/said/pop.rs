use crate::export::looks::core::space::{clamp01, over, put, smooth};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::kit::said;
use crate::export::looks::ink::kit::style;
use crate::export::looks::ink::letters::block::{Align, Block, Room};
use crate::export::looks::ink::pen::paint::{on, Rgb, INK, PAPER};
use crate::export::looks::ink::pen::write::Shade;
use crate::export::looks::ink::pen::{Edge, Pen, FILL};

const LASTS: f32 = 1.5;

// A word jumps out of every click: the first and the second one in turn.
pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let words = [said(n, "text"), said(n, "text2")];
    let (size, s) = (50.0 + 50.0 * n.s, style(&n.o));
    let room = Room {
        wide: pen.page.inner() - size,
        high: pen.page.size[1] * 0.4,
        rows: 4,
    };
    let blocks = words.map(|w| pen.set(w, s, size, room, Align::Middle));
    let Some(tone) = n.o.colour("colour") else {
        return;
    };
    for (i, h) in n.clicks.iter().enumerate() {
        let block = match i % 2 {
            1 if !blocks[1].empty() => &blocks[1],
            _ => &blocks[0],
        };
        if (0.0..LASTS).contains(&h.age) && !block.empty() {
            let at = put(&pen.page.on_window, h.at);
            pen.apart(|p| word(p, block, at, h.age, n.o.pick("look"), tone));
        }
    }
}

fn word(pen: &mut Pen, b: &Block, [x, y]: [f32; 2], age: f32, look: usize, tone: Rgb) {
    let ([w, h], z) = (pen.page.size, b.size);
    let p = over(clamp01(age / 0.26), 2.4);
    let out = smooth(age, 1.05, 1.45);
    let half = [b.wide / 2.0 + z * 0.42, b.high / 2.0 + z * 0.2];
    let up = half[1] + z * 0.42 + 26.0 * age + 40.0 * out;
    // Above the click, or below it when there is no room; and never beyond the page.
    let above = y - half[1] - z * 0.42 - 66.0 - half[1] > 12.0;
    let way = if above { -1.0 } else { 1.0 };
    let keep =
        |v: f32, half: f32, all: f32| v.clamp(half + 12.0, (all - half - 12.0).max(half + 12.0));
    let to = [
        keep(x, half[0], w),
        keep(y + way * up * p.min(1.0), half[1], h),
    ];
    let k = p.max(0.01);
    pen.alpha = 1.0 - out;
    pen.shift(to[0], to[1]);
    pen.turn(-0.05 + 0.05 * p.min(1.0));
    pen.scale(k, k);
    let on_block = 0..b.spots.len();
    if look > 0 {
        let (rim, edge) = (
            if look == 1 { PAPER } else { INK },
            Edge {
                outer: z * 0.12,
                ..FILL
            },
        );
        pen.cast(b, on_block.clone(), 0.0, 0.0, Shade::of(PAPER, 0.7));
        pen.some(b, on_block, 0.0, 0.0, edge, rim);
        return pen.write(b, 0.0, 0.0, tone);
    }
    let round = (z * 0.74).min(half[1]);
    pen.card([-half[0], -half[1], half[0], half[1]], round, tone, 0.9);
    let most = (half[0] - round - z * 0.1).max(0.0);
    let foot = (x - to[0]).clamp(-most, most);
    let edge = -way * (half[1] - 1.5);
    let tail = [
        [foot - z * 0.22, edge],
        [foot + z * 0.22, edge],
        [foot, edge - way * z * 0.32],
    ];
    pen.corner(tail, tone);
    pen.write(b, 0.0, 0.0, on(tone));
}
