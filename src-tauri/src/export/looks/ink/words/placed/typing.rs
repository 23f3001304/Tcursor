use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::kit::said;
use crate::export::looks::ink::kit::{clamped, dusk, leave, real, style};
use crate::export::looks::ink::letters::block::{Align, Block, Room};
use crate::export::looks::ink::letters::fonts::Font;
use crate::export::looks::ink::letters::text::Style;
use crate::export::looks::ink::pen::paint::{hex, Rgb, INK, PAPER};
use crate::export::looks::ink::pen::shapes::about;
use crate::export::looks::ink::pen::write::Shade;
use crate::export::looks::ink::pen::{Pen, FILL};

const LAMPS: [Rgb; 3] = [hex(0xff5f57), hex(0xfebc2e), hex(0x28c840)];
const SCREEN: Rgb = hex(0x101722);
const GREY: Rgb = hex(0x6b7a94);

pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let (look, place) = (n.o.pick("look"), n.o.pick("place"));
    let own = style(&n.o);
    let style = match look {
        2 => Style {
            font: Font::Typewriter,
            leap: 1.3,
            ..own
        },
        1 => Style { leap: 1.2, ..own },
        _ => own,
    };
    let size = 64.0 + 60.0 * n.s;
    let inner = pen.page.inner();
    let room = Room {
        wide: match look {
            0 => inner,
            1 => inner.min(1400.0) - size * 2.65,
            _ => inner.min(1500.0) - size * 2.5,
        },
        high: pen.page.size[1] * 0.62,
        rows: 10,
    };
    let b = pen.set(said(n, "text"), style, size, room, Align::Left);
    let (z, all) = (b.size, b.spots.len());
    let (now, spare) = real(&n.c);
    let long = (all as f32 * 0.075).min(2.2 + spare * 0.7);
    let typed = (clamped(now, 0.8, long) * all as f32) as usize;
    let e = n.c.smooth(0.2, 0.8) * leave(n, 4.5, 5.0);
    let blink = typed < all || (n.c.run * 1.8).fract() < 0.55;
    let leap = b.text.style.leap * z;
    let high = b.high.max(leap);
    let bars = [0.0, 0.7, 1.75][look] * z;
    let [mx, y] = [pen.page.mid()[0], pen.page.stand(place, high + bars)];
    if look == 0 {
        dusk(pen, place, high, e);
    }
    let Some(tone) = n.o.colour("colour") else {
        return;
    };
    pen.alpha = e;
    let (x, y) = match look {
        1 => bar(pen, &b, high, [mx, y]),
        2 => screen(pen, &b, high, [mx, y], tone),
        _ => (mx - b.wide / 2.0, y),
    };
    if look == 0 {
        pen.cast(&b, 0..typed, x, y, Shade::of(PAPER, 1.0));
    }
    let words = if look == 1 { INK } else { PAPER };
    pen.some(&b, 0..typed, x, y, FILL, words);
    if blink {
        let wide = z * if look == 2 { 0.5 } else { 0.075 };
        let (cx, cy) = match typed.checked_sub(1).map(|i| b.spots[i]) {
            Some(s) if b.text.runs_back(s.word) => (s.x - z * 0.07 - wide, s.y),
            Some(s) => (s.x + s.wide + z * 0.07, s.y),
            None if b.text.back => (b.wide - wide, (leap - high) / 2.0),
            None => (0.0, -high / 2.0 + leap / 2.0),
        };
        let at = [x + cx, y + cy - z * 0.48, x + cx + wide, y + cy + z * 0.44];
        pen.fill(at, wide * if look == 2 { 0.08 } else { 0.5 }, tone);
    }
}

// A search bar around the words. Both give back where the words start.
fn bar(pen: &mut Pen, b: &Block, high: f32, [mx, y]: [f32; 2]) -> (f32, f32) {
    let z = b.size;
    let wide = b.wide.max(z * 4.0);
    let (pad, icon) = (z * 0.75, z * 1.15);
    let tall = high + z * 0.7;
    pen.card(
        about([mx, y], wide + pad * 2.0 + icon, tall),
        z * 0.95,
        PAPER,
        1.0,
    );
    // The words begin next to the glass, on whichever side that is.
    let (side, from) = match b.text.back {
        true => (-1.0, mx + wide / 2.0 - icon / 2.0),
        false => (1.0, mx - wide / 2.0 + icon / 2.0),
    };
    let (cx, cy) = (
        from - icon * 0.62 * side,
        y - high / 2.0 + b.text.style.leap * z / 2.0,
    );
    pen.ring([cx, cy - z * 0.05], z * 0.27, z * 0.09, GREY);
    let handle = [
        [cx + z * 0.2, cy + z * 0.15],
        [cx + z * 0.38, cy + z * 0.33],
    ];
    pen.line(&handle, z * 0.09, GREY);
    (if b.text.back { from - b.wide } else { from }, y)
}

fn screen(pen: &mut Pen, b: &Block, high: f32, [mx, y]: [f32; 2], tone: Rgb) -> (f32, f32) {
    let z = b.size;
    let wide = b.wide.max(z * 5.0) + z * 0.5;
    let (w, head) = (wide + z * 2.5, z * 0.85);
    let at = about([mx, y], w, high + z * 1.75);
    pen.card(at, 24.0, SCREEN, 1.0);
    let r = (z * 0.1).clamp(6.0, 11.0);
    for (i, c) in LAMPS.into_iter().enumerate() {
        let x = at[0] + 24.0 + r + i as f32 * r * 3.7;
        pen.dot([x, at[1] + 24.0 + r], r, c);
    }
    let (x, y) = (at[0] + z * 1.75, at[1] + head + z * 0.3 + high / 2.0);
    let style = b.text.style;
    let first = y - high / 2.0 + style.leap * z / 2.0;
    pen.glyph('>', style, z, x - z * 0.62, first, tone);
    (x, y)
}
