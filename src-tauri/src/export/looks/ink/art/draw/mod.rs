mod fill;
pub mod line;
mod outline;
pub mod way;
pub mod words;

use super::live::Live;
use super::places::{frame, path, Frame, Places};
use crate::edit::art::num::Num;
use crate::edit::art::part::kinds::{Fill, Kind, Paper};
use crate::edit::art::part::Part;
use crate::edit::art::ready::icons::{filled, icon};
use crate::export::looks::core::space::{mix, P2};
use crate::export::looks::ink::pen::paint::Paint;
use crate::export::looks::ink::pen::{Edge, Pen, FILL};
use fill::{boxed, soft_oval, soft_under};
pub use fill::{paint, picked};
use line::{strokes, Stroke};
use outline::squared;
pub use outline::{outline, piece, riding};
use way::band;

const FINE: f32 = 0.12;

// Boxes, ovals, lines, paths and links.
pub fn shape(pen: &mut Pen, p: &Part, l: &Live, at: Frame, places: &Places, drawn: f32) {
    let [x, y, w, h] = at;
    let fill = p.fill.as_ref().and_then(|f| paint(l, f, at));
    let part = l.or(&p.part, 1.0).clamp(0.0, 1.0);
    let draw = l.or(&p.draw, 1.0).clamp(0.0, 1.0) * drawn;
    let line = l.tone(&p.line).filter(|_| !p.line.is_empty());
    let wide = l.or(&p.thick, 4.0);
    let mid = [x + w / 2.0, y + h / 2.0];
    let fine = FINE / pen.grows().max(1e-3);
    let whole = draw >= 1.0 && p.dash.is_none();
    match p.kind {
        Kind::Line if p.band() => return banded(pen, p, l, at, draw),
        Kind::Box if whole => {
            boxed(pen, p, l, at, l.round(p), fill);
            if let Some((c, a)) = line {
                pen.frame(
                    [x, y, x + w, y + h],
                    l.round(p),
                    wide,
                    Paint::from(c).thin(a),
                );
            }
            return;
        }
        Kind::Oval if part < 1.0 => {
            let round = (w - h).abs() < 1e-3;
            if let Some(c) = fill.filter(|_| part > 0.0) {
                let lines = piece(at, part, fine);
                soft_under(pen, p, l, &lines, fill, at);
                pen.shape(&lines, FILL, c);
            }
            if let Some((c, a)) = line {
                let paint = Paint::from(c).thin(a);
                if round {
                    pen.arc(mid, w / 2.0, part * draw, wide, paint);
                } else {
                    let s = Stroke {
                        wide,
                        dash: p.dash,
                        draw: part * draw,
                        tips: Default::default(),
                        paint,
                    };
                    strokes(pen, &outline(p, l, places, fine), &s);
                }
            }
            return;
        }
        Kind::Oval if (w - h).abs() < 1e-3 && whole && l.on_way.is_none() => {
            boxed(pen, p, l, at, w / 2.0, fill);
            if let Some((c, a)) = line {
                pen.ring(mid, w / 2.0, wide, Paint::from(c).thin(a));
            }
            return;
        }
        _ => {}
    }
    let lines = match l.on_way.filter(|_| p.kind == Kind::Oval) {
        Some(way) => squared(at, way.round, fine),
        None => outline(p, l, places, fine),
    };
    if !matches!(p.kind, Kind::Line | Kind::Link) || p.fill.is_some() {
        soft_under(pen, p, l, &lines, fill, at);
        if let Some(c) = fill {
            // While its line is still being drawn, the filling waits.
            let c = if line.is_some() {
                c.thin(((draw - 0.6) / 0.4).clamp(0.0, 1.0))
            } else {
                c
            };
            match l.or(&p.soft, 0.0) {
                soft if soft > 0.0 && p.kind == Kind::Oval => soft_oval(pen, at, soft, c),
                soft => pen.shape(&lines, Edge::soft(soft), c),
            }
        }
    }
    if let Some((c, a)) = line {
        let s = Stroke {
            wide,
            dash: p.dash,
            draw,
            tips: p.tips,
            paint: Paint::from(c).thin(a),
        };
        strokes(pen, &lines, &s);
    }
}

// What lies between two edges, as far as it is drawn, and a line along the first one.
fn banded(pen: &mut Pen, p: &Part, l: &Live, at: Frame, draw: f32) {
    let (x, y) = (l.or(&p.x, 0.0), l.or(&p.y, 0.0));
    let mut all = band(p, l, false);
    if draw < 1.0 {
        let on = draw * all.len().saturating_sub(1) as f32;
        let (i, q) = (on as usize, on.fract());
        let ends = all.get(i).copied().zip(all.get(i + 1).copied());
        all.truncate(i + 1);
        all.extend(ends.map(|(a, b)| [0, 1].map(|k| [0, 1].map(|n| mix(a[k][n], b[k][n], q)))));
    }
    if all.len() < 2 {
        return;
    }
    let [one, two] = [0, 1].map(|k| -> Vec<P2> {
        all.iter()
            .map(|both| [both[k][0] + x, both[k][1] + y])
            .collect()
    });
    let fill = p.fill.as_ref().and_then(|f| paint(l, f, at));
    let soft = l.or(&p.soft, 0.0);
    if p.shade > 0.0 || p.glow > 0.0 || soft > 0.0 {
        let round: Vec<P2> = one.iter().chain(two.iter().rev()).copied().collect();
        let round = [round];
        soft_under(pen, p, l, &round, fill, at);
        if let Some(c) = fill.filter(|_| soft > 0.0) {
            pen.shape(&round, Edge::soft(soft), c);
        }
    }
    if let Some(c) = fill.filter(|_| soft <= 0.0) {
        pen.strip(&one, &two, c);
    }
    if let Some((c, a)) = l.tone(&p.line).filter(|_| !p.line.is_empty()) {
        let s = Stroke {
            wide: l.or(&p.thick, 4.0),
            dash: p.dash,
            draw: 1.0,
            tips: p.tips,
            paint: Paint::from(c).thin(a),
        };
        strokes(pen, &[one], &s);
    }
}

// Paper without a size goes on for this many sheets to each side.
const ON: f32 = 8.0;
const GAP: f32 = 40.0;

pub fn paper(pen: &mut Pen, p: &Part, l: &Live) {
    let (x, y) = (l.or(&p.x, 0.0), l.or(&p.y, 0.0));
    let gap = l.or(&p.size, GAP).max(1.0);
    let most = l.art.size[0].max(l.art.size[1]) * ON;
    // It is cut between two dots, so that nothing shifts when it ends somewhere else.
    let far = (most / gap).ceil() * gap;
    let side = |from: f32, own: &Option<Num>| match own {
        Some(n) => [from, from + l.num(n)],
        None => [from - far, from + far],
    };
    let ([x0, x1], [y0, y1]) = (side(x, &p.w), side(y, &p.h));
    let on = [x0, y0, x1, y1];
    if let Some(c) = p.fill.as_ref().and_then(|f| paint(l, f, frame(p, l))) {
        pen.fill(on, 0.0, c);
    }
    let said = if p.line.is_empty() { "line" } else { &p.line };
    let Some((tone, alpha)) = l.tone(said) else {
        return;
    };
    let usual = if p.paper == Paper::Dots { 4.0 } else { 1.5 };
    let wide = l.or(&p.thick, usual);
    pen.paper(
        on,
        p.paper as u8 as f32,
        [gap, wide],
        Paint::from(tone).thin(alpha),
    );
}

// An icon is drawn with lines, or filled when its name says so.
pub fn sign(pen: &mut Pen, p: &Part, l: &Live, drawn: f32) {
    let name = match p.icon.as_str() {
        "row" => l.row.map_or("", |r| r.icon.as_str()),
        name => name,
    };
    let at = frame(p, l);
    let said = p.fill.clone().unwrap_or(Fill::One("ink".into()));
    let Some(c) = paint(l, &said, at) else { return };
    let draw = l.or(&p.draw, 1.0) * drawn;
    mark(pen, name, at, l.or(&p.thick, at[2] / 12.0), draw, c);
}

pub fn mark(pen: &mut Pen, name: &str, [x, y, w, h]: Frame, wide: f32, draw: f32, c: Paint) {
    let Some(all) = icon(name) else { return };
    let k = [w / 24.0, h / 24.0];
    let fine = FINE / pen.grows().max(1e-3) / k[0].max(1e-3);
    for d in all {
        let Some(o) = path(d) else { continue };
        let on = |q: P2| [x + q[0] * k[0], y + q[1] * k[1]];
        let lines: Vec<Vec<P2>> = o
            .flat(fine)
            .into_iter()
            .map(|line| line.into_iter().map(on).collect())
            .collect();
        if filled(name) {
            pen.shape(&lines, FILL, c.thin(draw.clamp(0.0, 1.0)));
            continue;
        }
        let s = Stroke {
            wide,
            dash: None,
            draw,
            tips: Default::default(),
            paint: c,
        };
        strokes(pen, &lines, &s);
    }
}
