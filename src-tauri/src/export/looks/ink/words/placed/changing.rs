use crate::export::looks::core::space::{mix, smooth};
use crate::export::looks::core::state::{Now, State};
use crate::export::looks::ink::kit::said;
use crate::export::looks::ink::kit::{dusk, leave, real, style};
use crate::export::looks::ink::letters::block::{Align, Block, Room};
use crate::export::looks::ink::letters::text::Text;
use crate::export::looks::ink::pen::paint::{on, PAPER};
use crate::export::looks::ink::pen::write::Shade;
use crate::export::looks::ink::pen::{Pen, FILL};

const MOST: usize = 24;

// The sentence and its last word. They stand on one line when that leaves them big enough, else the
// changing word gets a line of its own.
struct Set {
    head: Block,
    list: Vec<Block>,
    beside: bool,
}

fn set(pen: &mut Pen, n: &Now, size: f32) -> Set {
    let s = style(&n.o);
    let words = said(n, "list").split([',', ';', '،', '؛']).map(str::trim);
    let words: Vec<&str> = words.filter(|w| !w.is_empty()).take(MOST).collect();
    let line = |wide: f32| Room {
        wide,
        high: 1e6,
        rows: 1,
    };
    let inner = pen.page.inner();
    let mut widest = |z: f32| {
        let all = words
            .iter()
            .map(|w| pen.set(w, s, z, line(1e6), Align::Left));
        all.map(|b| b.wide).fold(0.0, f32::max)
    };
    let most = widest(size);
    let head = Block::fit(Text::new(s, said(n, "text")), size, line(1e6), Align::Left);
    let gap = size * 0.42;
    let k = (inner / (head.wide + gap + most + size * 0.2)).min(1.0);
    let beside = !head.empty() && k > 0.72;
    let z = if beside {
        size * k
    } else {
        size.min(size * inner / (most + size * 0.36).max(1.0))
    };
    let (room, align) = match beside {
        true => (line(1e6), Align::Left),
        false => (pen.page.room(0.5, 5), Align::Middle),
    };
    let head = pen.set(
        said(n, "text"),
        s,
        if beside { z } else { size },
        room,
        align,
    );
    let align = if beside { Align::Left } else { Align::Middle };
    let list = words.iter().map(|w| pen.set(w, s, z, line(1e6), align));
    Set {
        head,
        list: list.collect(),
        beside,
    }
}

pub fn ink(pen: &mut Pen, n: &Now, _: &State) {
    let Set { head, list, beside } = set(pen, n, 110.0 + 80.0 * n.s);
    let (place, Some(tone)) = (n.o.pick("place"), n.o.colour("colour")) else {
        return;
    };
    let z = list.first().map_or(head.size, |b| b.size);
    // How far the box around the words goes up and down.
    let half = |b: &Block| b.reach(0.62).into_iter().fold(0.0, f32::max);
    let half = list.iter().map(half).fold(z * 0.62, f32::max);
    let more = 2.0 * (half - z * 0.62);
    let own = if list.is_empty() {
        0.0
    } else {
        z * 1.34 + more
    };
    let high = if beside { own } else { head.high + own };
    let (cx, y) = (pen.page.mid()[0], pen.page.stand(place, high));
    let e = n.c.smooth(0.2, 0.9) * leave(n, 4.5, 5.0);
    dusk(pen, place, high, e);
    pen.alpha = e;
    let (i, f) = turn(n, list.len());
    let (was, now) = (list.get(i.wrapping_sub(1)).or(list.last()), list.get(i));
    let wide = match (was, now) {
        (Some(a), Some(b)) => mix(a.wide, b.wide, f),
        _ => 0.0,
    };
    let gap = z * 0.42;
    let (hx, hy, x0, wy) = if beside {
        let left = cx - (head.wide + gap + wide) / 2.0;
        match head.text.back {
            true => (left + wide + gap, y, left, y),
            false => (left, y, left + head.wide + gap, y),
        }
    } else {
        let top = y - high / 2.0;
        (
            cx,
            top + head.high / 2.0,
            cx - wide / 2.0,
            top + head.high + own / 2.0,
        )
    };
    pen.cast(&head, 0..head.spots.len(), hx, hy, Shade::of(PAPER, 1.0));
    pen.write(&head, hx, hy, PAPER);
    let boxed = n.o.is("look", "box");
    let at = [x0 - z * 0.18, wy - half, x0 + wide + z * 0.18, wy + half];
    if list.is_empty() {
        return;
    }
    if boxed {
        pen.card(at, z * 0.24, tone, 0.7);
    }
    let words = if boxed { on(tone) } else { tone };
    let x = if beside { x0 } else { cx };
    let mut one = |b: Option<&Block>, dy: f32| {
        let Some(b) = b.filter(|_| dy.abs() < 0.999) else {
            return;
        };
        let y = wy + dy * z * 1.3 + dy * more;
        pen.apart(|pen| {
            if !boxed {
                let s = Shade::of(tone, 1.0);
                let alpha = s.alpha * (1.0 - dy.abs() * 1.6).max(0.0);
                pen.cast(b, 0..b.spots.len(), x, y, Shade { alpha, ..s });
            }
            pen.within(at, if boxed { z * 0.24 } else { 0.0 });
            pen.some(b, 0..b.spots.len(), x, y, FILL, words);
        });
    };
    if f < 1.0 {
        one(was, -f);
    }
    one(now, 1.0 - f);
}

// Which word is on, and how far it has come. The list starts again when the block is long.
fn turn(n: &Now, words: usize) -> (usize, f32) {
    if words == 0 {
        return (0, 1.0);
    }
    let (now, spare) = real(&n.c);
    let span = 3.6 + spare;
    let rounds = (span / (words as f32 * 1.15)).floor().max(1.0);
    let step = span / (words as f32 * rounds);
    let q = ((now - 0.7) / step).clamp(0.0, words as f32 * rounds - 0.001);
    let f = if q < 1.0 {
        1.0
    } else {
        smooth(q.fract() * step, 0.0, 0.36_f32.min(step * 0.6))
    };
    (q as usize % words, f)
}
