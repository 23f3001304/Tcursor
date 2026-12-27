use crate::export::looks::core::space::{mix, Pose, FLAT};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::kit::said;
use crate::export::looks::ink::kit::{leave, style};
use crate::export::looks::ink::letters::block::{Align, Block, Room};
use crate::export::looks::ink::letters::text::Text;
use crate::export::looks::ink::pen::{Edge, Pen, FILL};

// The word and the window as one group in the middle of the page; the window hides the word's feet.
struct Stage {
    block: Block,
    // The middle of the block and the top of the window on the page.
    word: f32,
    top: f32,
    grow: f32,
    k: f32,
}

const HIDDEN: f32 = 0.2;

fn stage(n: &Now) -> Stage {
    let [x0, y0, x1, y1] = n.room;
    let k = 1080.0 / (x1 - x0).min(y1 - y0);
    let (w, h) = ((x1 - x0) * k, (y1 - y0) * k);
    let grow = (0.59 * h / (n.win[1] * k))
        .min(0.92 * w / (n.win[0] * k))
        .min(1.0);
    let window = grow * n.win[1] * k;
    let runs = n.o.is("moves", "runs-past");
    let (style, size) = (style(&n.o), 300.0 + 170.0 * n.s);
    let room = Room {
        wide: if runs { 1e6 } else { w * 0.94 },
        high: (h * 0.93 - window).max(h * 0.2) + size * 0.5,
        rows: if runs { 1 } else { 5 },
    };
    let block = Block::fit(Text::new(style, said(n, "text")), size, room, Align::Middle);
    let (size, rows) = (block.size, block.lines.len());
    // Marks stand higher than capitals, and what lies below the line in these scripts tells letters apart.
    let ([up, down], drop) = (block.text.tall, style.face().drop);
    let cap = if up > 0.0 {
        (up + drop).max(0.716)
    } else {
        0.716
    } * size;
    let mut signs = block.text.signs.iter().map(|s| s.glyph);
    let low = signs.any(|g| g.made() && !g.coloured());
    let sunk = match rows > 1 {
        _ if low => -(0.94 * (down - drop)).max(0.06) * size,
        true => -0.06 * size,
        false => HIDDEN * cap,
    };
    let seen = block.high - block.text.style.leap * size + cap - sunk;
    let grow = grow.min((h * 0.93 - seen) / (n.win[1] * k));
    let window = grow * n.win[1] * k;
    let top = ((h - seen - window) / 2.0).max(h * 0.05) + seen;
    let last = block.lines.last().map_or(0.0, |l| l.y);
    Stage {
        word: top + sunk - last - style.face().drop * size,
        block,
        top,
        grow,
        k,
    }
}

pub fn tell(n: &Now) -> State {
    let s = stage(n);
    let e = n.c.hold(0.1, 1.2, 4.6, 5.3);
    let high = s.grow * n.win[1];
    let mid = [
        (n.room[0] + n.room[2]) / 2.0,
        n.room[1] + s.top / s.k + high / 2.0,
    ];
    State {
        pose: Some(Pose {
            grow: mix(1.0, s.grow, e),
            x: (mid[0] - n.win[0] / 2.0) * e,
            y: (mid[1] - n.win[1] / 2.0) * e,
            ..FLAT
        }),
        ..State::default()
    }
}

pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let s = stage(n);
    let Some(tone) = n.o.colour("colour") else {
        return;
    };
    let block = pen.adopt(s.block);
    let e = n.c.smooth(0.5, 1.7) * leave(n, 4.4, 5.0);
    let [w, _] = pen.page.size;
    let y = s.word + (1.0 - e) * 0.8 * block.size.min(330.0);
    let edge = if n.o.is("look", "outline") {
        Edge {
            outer: block.size * 0.016,
            inner: 0.0,
            soft: 0.0,
        }
    } else {
        FILL
    };
    pen.alpha = (e * 3.0).min(1.0);
    if !n.o.is("moves", "runs-past") {
        let sway = match n.o.is("moves", "sways") {
            true => n.c.sway(5.4, w * 0.031),
            false => 0.0,
        };
        let sway = sway.clamp(-1.0, 1.0) * ((w - block.wide) / 2.0 - 12.0).clamp(0.0, w * 0.031);
        return pen.some(&block, 0..block.spots.len(), w / 2.0 + sway, y, edge, tone);
    }
    let step = block.wide + block.size * 0.7;
    // The words come in with the end that is read first.
    let on = (n.c.run * 260.0) % step;
    let from = if block.text.back { on - step } else { -on };
    let mut x = from - block.size * 0.35;
    while x < w && !block.empty() {
        pen.seen(&block, x + block.wide / 2.0, y, edge, tone);
        x += step;
    }
}
