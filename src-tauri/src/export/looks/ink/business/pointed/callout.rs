use crate::export::looks::core::space::{mix, mix2, put, smooth, within, P2};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::business::parts::{from_right, inside, QUIET};
use crate::export::looks::ink::kit::{plain, said, BODY};
use crate::export::looks::ink::letters::block::{Align, Room};
use crate::export::looks::ink::pen::paint::{hex, Paint, Rgb, INK, PAPER};
use crate::export::looks::ink::pen::Pen;

const PALE: Rgb = hex(0xc3cde0);
const EDGE: f32 = 28.0;

pub fn tell(n: &Now) -> State {
    State {
        dark: 0.5 * n.c.hold(0.1, 1.1, 4.3, 5.3),
        ..State::default()
    }
}

// Where the label lies, the line to it, and the point it grows out of.
struct Way {
    label: [f32; 4],
    line: Vec<P2>,
    from: P2,
}

// Beside the point, on the wanted side if there is room, else on the other one; on a narrow page above
// or below it.
fn way([x, y]: P2, [w, h]: P2, page: P2, right: bool) -> Way {
    let fits = |right: bool| match right {
        true => x + 200.0 + w + EDGE <= page[0],
        false => x - 200.0 - w - EDGE >= 0.0,
    };
    let above = y - 130.0 - h / 2.0 > EDGE;
    let side = if fits(right) { right } else { !right };
    if fits(side) {
        let d = if side { 1.0 } else { -1.0 };
        let ly = if above { y - 130.0 } else { y + 130.0 };
        let ly = ly.min(page[1] - h / 2.0 - EDGE);
        let end = [x + 200.0 * d, ly];
        let x0 = if side { end[0] } else { end[0] - w };
        return Way {
            label: [x0, ly - h / 2.0, x0 + w, ly + h / 2.0],
            line: vec![[x, y], [x + 130.0 * d, ly], end],
            from: end,
        };
    }
    let most = (page[0] - w - EDGE).max(EDGE);
    let x0 = (x - w * if right { 0.3 } else { 0.7 }).clamp(EDGE.min(most), most);
    let above = y - 110.0 - h > EDGE;
    let (y0, foot) = match above {
        true => (y - 110.0 - h, y - 110.0),
        false => (y + 110.0, y + 110.0),
    };
    let from = [within(x, x0 + 30.0, x0 + w - 30.0), foot];
    Way {
        label: [x0, y0, x0 + w, y0 + h],
        line: vec![[x, y], from],
        from,
    }
}

// The first part of a line, `p` from 0 to 1.
fn part(line: &[P2], p: f32) -> Vec<P2> {
    let long = |a: P2, b: P2| (b[0] - a[0]).hypot(b[1] - a[1]);
    let all: f32 = line.windows(2).map(|w| long(w[0], w[1])).sum();
    let (mut left, mut out) = (all * p, vec![line[0]]);
    for w in line.windows(2) {
        let own = long(w[0], w[1]);
        out.push(mix2(w[0], w[1], (left / own.max(1e-3)).clamp(0.0, 1.0)));
        left -= own;
        if left <= 0.0 {
            break;
        }
    }
    out
}

pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let Some(tone) = n.o.colour("colour") else {
        return;
    };
    let (k, dark) = (0.8 + 0.4 * n.s, n.o.is("look", "dark"));
    let page = pen.page.size;
    let [x0, y0, x1, y1] = n.part(1.0, 1.0);
    let at = put(&pen.page.on_window, [(x0 + x1) / 2.0, (y0 + y1) / 2.0]);
    let at = [
        within(at[0], 24.0, page[0] - 24.0),
        within(at[1], 24.0, page[1] - 24.0),
    ];
    let e = |a: f32, b: f32| n.c.smooth(a, b) * (1.0 - n.c.smooth(4.2, 4.7));
    let (dot, run, card) = (e(0.7, 1.1), e(1.0, 1.6), e(1.45, 2.0));
    let pad = 36.0 * k;
    let room = |high: f32| Room {
        wide: (page[0] - 2.0 * EDGE - 2.0 * pad).min(if page[0] > 1300.0 { 620.0 } else { 700.0 }),
        high,
        rows: 4,
    };
    let title = plain(720, -0.015, 1.14);
    let title = pen.set(
        said(n, "title"),
        title,
        44.0 * k,
        room(page[1] * 0.2),
        Align::Left,
    );
    let sub = pen.set(
        said(n, "sub"),
        BODY,
        30.0 * k,
        room(page[1] * 0.2),
        Align::Left,
    );
    let (fill, ink, quiet) = match dark {
        true => (INK, PAPER, PALE),
        false => (PAPER, INK, QUIET),
    };
    if !(title.empty() && sub.empty()) {
        let gap = if title.empty() || sub.empty() {
            0.0
        } else {
            4.0 * k
        };
        let words = title.high + gap + sub.high;
        let size = [title.wide.max(sub.wide) + 2.0 * pad, words + 46.0 * k];
        let way = way(at, size, page, !n.o.is("side", "left"));
        if run > 0.0 {
            let line = part(&way.line, run);
            pen.line_shade(&line, 5.0, 7.0, 0.45);
            pen.line(&line, 5.0, fill);
        }
        let [x0, y0, x1, y1] = way.label;
        let [fx, fy] = way.from;
        let grown = match way.line.len() > 2 {
            true => [mix(fx, x0, card), y0, mix(fx, x1, card), y1],
            false => [x0, mix(fy, y0, card), x1, mix(fy, y1, card)],
        };
        pen.card(grown, 18.0, fill, card);
        let q = smooth(card, 0.5, 1.0);
        let (x, top) = (x0 + pad, y0 + 23.0 * k);
        let (column, back) = (title.wide.max(sub.wide), from_right(&[&title, &sub]));
        let (xt, xs) = (x + title.inset(column, back), x + sub.inset(column, back));
        inside(pen, &title, [xt, top + title.high / 2.0], ink, |_| q, grown);
        inside(
            pen,
            &sub,
            [xs, top + words - sub.high / 2.0],
            quiet,
            |_| q,
            grown,
        );
    }
    let pulse = (n.c.run * 0.8) % 1.0;
    pen.dot(
        at,
        16.0 + 44.0 * pulse,
        Paint::from(tone).thin(dot * (1.0 - pulse)),
    );
    let r = 17.0 * dot;
    pen.card([at[0] - r, at[1] - r, at[0] + r, at[1] + r], r, PAPER, 0.6);
    pen.dot(at, r * 0.62, tone);
}
