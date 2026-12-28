use super::super::draw::words::{cut, said, wide};
use super::super::live::Live;
use super::super::places::{frame, size, Frame};
use super::super::stage::{free, Held};
use super::due::{due, Over};
use crate::edit::art::part::kinds::Kind;
use crate::edit::art::part::stage::Pin;
use crate::edit::art::part::Part;
use crate::edit::words::ink::Side;
use crate::export::looks::core::space::{smooth, within};
use crate::export::looks::ink::free::set::style;
use crate::export::looks::ink::pen::paint::Paint;
use crate::export::looks::ink::pen::turn::{after, put, undo};
use crate::export::looks::ink::pen::Pen;
use std::collections::HashMap;

// How wide its line is, how much larger its dot, and how far a label stays from the edge of the page.
const THICK: f32 = 2.5;
const DOT: f32 = 2.4;
const EDGE: f32 = 0.025;
// The line ends this far before bare letters.
const GAP: f32 = 10.0;
// How far a plate reaches out beyond its words, to the sides and up, and how round it is, in heights of its letters.
const PLATE: [f32; 3] = [0.56, 0.24, 0.42];

// What a label covers, with its plate.
fn covers(p: &Part, pin: &Pin, l: &Live) -> Frame {
    let [mut x, y, mut w, h] = frame(p, l);
    if p.kind != Kind::Words {
        return [x, y, w, h];
    }
    let high = size(p, l);
    if p.w.is_none() {
        let style = style(&cut(p, l));
        let own = wide(&said(&p.text, l), style, high);
        x += match p.side.unwrap_or(Side::Middle) {
            Side::Left => 0.0,
            Side::Middle => (w - own) / 2.0,
            Side::Right => w - own,
        };
        w = own;
    }
    let [side, up] = match pin.plate.is_empty() {
        true => [0.0; 2],
        false => [PLATE[0] * high, PLATE[1] * high],
    };
    [x - side, y - up, w + 2.0 * side, h + 2.0 * up]
}

// The plate behind the words of a label.
pub fn plate(pen: &mut Pen, p: &Part, l: &Live) {
    let pin = p.solid.pin.as_ref().filter(|n| !n.plate.is_empty());
    let Some((pin, (tone, alpha))) = pin.and_then(|n| Some((n, l.tone(&n.plate)?))) else {
        return;
    };
    let [x, y, w, h] = covers(p, pin, l);
    let round = l.or(&p.round, PLATE[2] * size(p, l)).min(h / 2.0);
    let paint = Paint::from(tone).thin(alpha);
    pen.fill([x, y, x + w, y + h], round, paint);
}

// Moves the pen so that a part counts from the spot it holds on to, and draws the line to it. Says whether
// anything of that can be seen.
pub fn pinned<'a>(
    pen: &mut Pen,
    p: &'a Part,
    pin: &Pin,
    l: &Live<'a>,
    over: Over<'a>,
    held: &HashMap<&str, Held>,
) -> bool {
    let own = due(p, l, over);
    let l = &own.live;
    let has = |(id, h): &(&&str, &Held)| pin.to == **id || h.cast.find(&pin.to, l.i).is_some();
    let found = held.iter().find(has);
    let Some((spot, seen, h)) = found.and_then(|(id, h)| {
        let (spot, seen) = h.spot(pin, id, l)?;
        Some((spot, seen, h))
    }) else {
        return false;
    };
    // It goes when its spot leaves the page.
    let [px, py] = put(&h.at, spot);
    let [pw, ph] = pen.page.size;
    let edge = px.min(pw - px).min(py).min(ph - py);
    let seen = seen * smooth(edge, 0.0, pw.min(ph) * EDGE);
    let there = own.moved.there();
    let alpha = l.or(&p.alpha, 1.0).clamp(0.0, 1.0);
    if seen * there * alpha <= 0.002 {
        return false;
    }
    let spot = put(&after(&undo(&pen.at), &h.at), spot);
    pen.alpha *= seen;
    pen.shift(spot[0], spot[1]);
    let [mut x, mut y, w, h] = covers(p, pin, l);
    // On the sheet itself a label stays where one can see it.
    let mut by = [0.0; 2];
    if l.art.parts.iter().any(|q| std::ptr::eq(q, p)) {
        let whole = l.art.size;
        let edge = whole[0].min(whole[1]) * EDGE;
        let seen = free(pen, l, [0.0, 0.0, whole[0], whole[1]]);
        by = [(x, w, 0), (y, h, 1)].map(|(at, long, i)| {
            let out = (whole[i] - seen[i]) / 2.0 + edge;
            at.min(whole[i] - out - long - spot[i]).max(out - spot[i]) - at
        });
        (x, y) = (x + by[0], y + by[1]);
    }
    let end = [within(0.0, x, x + w), within(0.0, y, y + h)];
    let long = end[0].hypot(end[1]);
    let bare = matches!(p.kind, Kind::Words | Kind::Icon) && pin.plate.is_empty();
    let end = end.map(|v| v * (1.0 - if bare { GAP / long.max(GAP) } else { 0.0 }));
    if long > 1.0 {
        let said = if pin.line.is_empty() {
            "ink"
        } else {
            &pin.line
        };
        let wide = l.or(&pin.thick, THICK);
        if let Some((tone, own)) = l.tone(said).filter(|_| wide > 0.0) {
            let paint = Paint::from(tone).thin(own * alpha * (there * 3.0).min(1.0));
            pen.dot([0.0, 0.0], wide * DOT, paint);
            pen.line(&[[0.0, 0.0], end.map(|v| v * there)], wide, paint);
        }
    }
    pen.shift(by[0], by[1]);
    true
}
