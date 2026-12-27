use super::{beside, page, place, stand};
use crate::export::looks::core::space::P2;
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::business::parts::{from_right, tick, up};
use crate::export::looks::ink::kit::{plain, said, HEAD};
use crate::export::looks::ink::letters::block::{Align, Block};
use crate::export::looks::ink::letters::text::{Style, Text};
use crate::export::looks::ink::pen::paint::PAPER;
use crate::export::looks::ink::pen::Pen;

const POINT: Style = plain(520, -0.015, 1.26);

struct Points {
    head: Block,
    list: Vec<Block>,
    k: f32,
    wide: f32,
    high: f32,
}

// A heading and up to three points, as large as the space allows.
fn points(n: &Now, [w, h]: P2, start: f32) -> Points {
    let mut k = start;
    loop {
        let set = |key, s, size: f32, wide: f32| {
            Block::at(Text::new(s, said(n, key)), size * k, wide, Align::Left)
        };
        let head = set("head", HEAD, 68.0, w);
        let list = ["p1", "p2", "p3"].map(|key| set(key, POINT, 38.0, w - 76.0 * k));
        let list: Vec<Block> = list.into_iter().filter(|b| !b.empty()).collect();
        let gap = if head.empty() || list.is_empty() {
            0.0
        } else {
            34.0 * k
        };
        let rows: f32 = list.iter().map(|b| b.high + 32.0 * k).sum();
        let high = head.high + gap + (rows - 32.0 * k).max(0.0);
        if high <= h || k < 0.3 {
            let own = list.iter().map(|b| b.wide + 76.0 * k).fold(0.0, f32::max);
            return Points {
                wide: head.wide.max(own),
                head,
                list,
                k,
                high,
            };
        }
        k *= 0.93;
    }
}

fn fitted(n: &Now) -> Points {
    let [w, h] = page(n);
    if beside([w, h]) {
        return points(n, [0.287 * w, 0.84 * h], (w / 1920.0).min(1.0));
    }
    points(
        n,
        [w - 152.0, h * 0.44],
        if h > w * 1.4 { 1.25 } else { 1.0 },
    )
}

pub fn tell(n: &Now) -> State {
    let right = !n.o.is("side", "left");
    let p = place(n, right, fitted(n).high);
    stand(n, &p, right, n.c.hold(0.2, 1.3, 4.9, 5.8))
}

pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let Some(tone) = n.o.colour("colour") else {
        return;
    };
    let words = fitted(n);
    let p = place(n, !n.o.is("side", "left"), words.high);
    let k = words.k;
    let (x, mut y) = if p.beside {
        (p.free[0], (p.free[1] + p.free[3] - words.high) / 2.0)
    } else {
        ((p.page[0] - words.wide) / 2.0, p.free[1])
    };
    let e = |d: f32| n.c.smooth(0.9 + d, 1.5 + d) * (1.0 - n.c.smooth(4.7, 5.2));
    let head = pen.adopt(words.head);
    let column = words.wide;
    let all: Vec<&Block> = std::iter::once(&head).chain(&words.list).collect();
    let back = from_right(&all);
    let hx = x + head.inset(column, back);
    up(pen, &head, [hx, y + head.high / 2.0], PAPER, |i| {
        e(i as f32 * 0.08)
    });
    y += head.high + if head.empty() { 0.0 } else { 34.0 * k };
    for (i, b) in words.list.into_iter().enumerate() {
        let (b, p) = (pen.adopt(b), e(0.45 + i as f32 * 0.5));
        let first = y + b.text.style.leap * b.size / 2.0;
        // The tick stands where the words begin.
        let (tx, bx) = match back {
            true => (column - 24.0 * k, column - 76.0 * k - b.wide),
            false => (24.0 * k, 76.0 * k),
        };
        tick(pen, [x + tx, first], 24.0 * k, p, tone);
        up(pen, &b, [x + bx, y + b.high / 2.0], PAPER, |_| p);
        y += b.high + 32.0 * k;
    }
}
