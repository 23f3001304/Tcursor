use super::super::super::draw::words::{cut, said};
use super::super::super::live::Live;
use super::super::super::places::size;
use super::Bodies;
use crate::edit::art::part::Part;
use crate::edit::words::ink::Side;
use crate::export::looks::ink::atlas::draw::outline::outline;
use crate::export::looks::ink::free::set::style;
use crate::export::looks::ink::letters::block::{Align, Block};
use crate::export::looks::ink::letters::fonts::Glyph;
use crate::export::looks::ink::letters::text::Text;
use crate::export::looks::solid::shapes::pull;
use crate::export::looks::solid::Place;

// How many units an em has while its outline is made of straight pieces.
const FINE: f32 = 120.0;

// Words as bodies, set as they are on a sheet. A letter is made once for a depth and then stands wherever it is
// needed. INVARIANT: letters that hang together are one body.
pub fn words(p: &Part, l: &Live, mid: [f32; 2], k: f32, deep: f32, round: Option<f32>) -> Bodies {
    let mut text = said(&p.text, l);
    if p.letters.star.is_some() {
        text = text.replace('*', "");
    }
    let most = p.w.as_ref().map(|n| l.num(n));
    let side = p.side.unwrap_or(match most {
        Some(_) => Side::Left,
        None => Side::Middle,
    });
    let align = match side {
        Side::Left => Align::Left,
        Side::Middle => Align::Middle,
        Side::Right => Align::Right,
    };
    let (x, y) = (l.or(&p.x, 0.0), l.or(&p.y, 0.0));
    let left = match (side, most) {
        (Side::Middle, Some(w)) => x + w / 2.0,
        (Side::Right, Some(w)) => x + w,
        _ => x,
    };
    let top = y + p.h.as_ref().map_or(0.0, |n| l.num(n)) / 2.0;
    let own = size(p, l);
    // The deeper letters are, the more of the next one they hide.
    let wide = 0.012 + (deep / (own * k).max(1e-6)).clamp(0.0, 0.5) * 0.1;
    let mut face = cut(p, l);
    if p.letters.space.is_none() && face.font != "typewriter" {
        face.space = wide;
    }
    let style = style(&face);
    let lines = text.lines().filter(|t| !t.trim().is_empty());
    let blocks: Vec<Block> = lines
        .map(|t| Block::at(Text::new(style, t), own, most.unwrap_or(f32::MAX), align))
        .collect();
    let high: f32 = blocks.iter().map(|b| b.high).sum();
    let mut line = top - high / 2.0;
    let mut out = Vec::new();
    for b in &blocks {
        let base = line + b.high / 2.0 + style.face().drop * b.size;
        line += b.high;
        let em = b.size * k;
        let mut set = |g: Glyph, x: f32, y: f32| {
            let edges = outline(&g, FINE);
            if edges.is_empty() || em <= 0.0 {
                return;
            }
            let deep = deep / em * FINE;
            let edge = round.map_or(FINE * 0.02, |r| r / em * FINE).min(deep / 2.0);
            let at = [(left + x - mid[0]) * k, (mid[1] - base - y) * k, 0.0];
            let place = Place::at(at).after(&Place::sized([em / FINE; 3]));
            out.push((pull(&edges, deep, edge), place));
        };
        let mut i = 0;
        while i < b.spots.len() {
            let s = b.spots[i];
            let letter = &b.text.letters[s.letter];
            let whole = b.whole(i);
            if let Some(piece) = letter.piece.filter(|_| whole.is_some()) {
                set(b.text.pieces[piece].glyph, s.x, s.y);
            } else {
                for n in letter.signs.clone() {
                    let sign = b.text.signs[n];
                    set(sign.glyph, s.x + sign.x * b.size, s.y);
                }
            }
            i = whole.map_or(i + 1, |w| w.end);
        }
    }
    out
}
