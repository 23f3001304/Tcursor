use super::super::live::Live;
use super::super::places::frame;
use super::super::stage::Held;
use super::due::{due, Over};
use crate::edit::art::part::kinds::Kind;
use crate::edit::art::part::stage::Pin;
use crate::edit::art::part::Part;
use crate::export::looks::ink::pen::paint::Paint;
use crate::export::looks::ink::pen::turn::{after, put, undo};
use crate::export::looks::ink::pen::Pen;
use std::collections::HashMap;

// How wide its line is, how much larger its dot, and how far a label stays from the edge of the sheet.
const THICK: f32 = 2.5;
const DOT: f32 = 2.4;
const EDGE: f32 = 0.025;
// The line ends this far before bare letters.
const GAP: f32 = 10.0;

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
    let has = |(id, h): &(&&str, &Held)| pin.to == **id || h.cast.find(&pin.to, l.i).is_some();
    let found = held.iter().find(has);
    let Some((spot, seen, h)) = found.and_then(|(id, h)| {
        let (spot, seen) = h.spot(pin, id, l)?;
        Some((spot, seen, h))
    }) else {
        return false;
    };
    let own = due(p, l, over);
    let there = own.moved.there();
    if seen * there <= 0.002 {
        return false;
    }
    let l = &own.live;
    let spot = put(&after(&undo(&pen.at), &h.at), spot);
    pen.alpha *= seen;
    pen.shift(spot[0], spot[1]);
    let [mut x, mut y, w, h] = frame(p, l);
    // On the sheet itself a label never leaves it.
    let mut by = [0.0; 2];
    if l.art.parts.iter().any(|q| std::ptr::eq(q, p)) {
        let edge = l.art.size[0].min(l.art.size[1]) * EDGE;
        by = [(x, w, 0), (y, h, 1)].map(|(at, long, i)| {
            let most = l.art.size[i] - edge - long - spot[i];
            at.min(most).max(edge - spot[i]) - at
        });
        (x, y) = (x + by[0], y + by[1]);
    }
    let end = [0.0f32.clamp(x, x + w), 0.0f32.clamp(y, y + h)];
    let long = end[0].hypot(end[1]);
    let bare = matches!(p.kind, Kind::Words | Kind::Icon);
    let end = end.map(|v| v * (1.0 - if bare { GAP / long.max(GAP) } else { 0.0 }));
    if long > 1.0 {
        let said = if pin.line.is_empty() {
            "ink"
        } else {
            &pin.line
        };
        if let Some((tone, alpha)) = l.tone(said) {
            let wide = l.or(&pin.thick, THICK);
            let paint = Paint::from(tone).thin(alpha * (there * 3.0).min(1.0));
            pen.dot([0.0, 0.0], wide * DOT, paint);
            pen.line(&[[0.0, 0.0], end.map(|v| v * there)], wide, paint);
        }
    }
    pen.shift(by[0], by[1]);
    true
}
