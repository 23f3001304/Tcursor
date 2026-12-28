pub mod line;
mod outline;
pub mod words;

use super::live::Live;
use super::places::{frame, path, Frame, Places};
use crate::edit::art::num::Num;
use crate::edit::art::part::kinds::{Fill, Kind, Paper};
use crate::edit::art::part::Part;
use crate::edit::art::ready::icons::{filled, icon};
use crate::export::looks::core::space::P2;
use crate::export::looks::ink::pen::paint::{Paint, NIGHT};
use crate::export::looks::ink::pen::{Edge, Pen, FILL};
use line::{strokes, Stroke};
pub use outline::{outline, piece, riding};

const FINE: f32 = 0.12;

// A colour or a run of them over this box.
pub fn paint(l: &Live, f: &Fill, [x, y, w, h]: Frame) -> Option<Paint> {
    match f {
        Fill::One(c) => {
            let (tone, alpha) = l.tone(c)?;
            Some(Paint::from(tone).thin(alpha))
        }
        Fill::Many(s) => {
            let all: Vec<_> = s.tones.iter().filter_map(|c| l.tone(c)).collect();
            let last = *all.last()?;
            let four = [0, 1, 2, 3].map(|i| all.get(i).copied().unwrap_or(last));
            let at = match all.len() {
                0..=2 => [1.0, 1.0],
                3 => [0.5, 1.0],
                _ => [1.0 / 3.0, 2.0 / 3.0],
            };
            let (sin, cos) = s.turn.to_radians().sin_cos();
            let half = (w * cos.abs() + h * sin.abs()) / 2.0;
            let mid = [x + w / 2.0, y + h / 2.0];
            let on = |k: f32| [mid[0] + cos * half * k, mid[1] + sin * half * k];
            Some(Paint::four(four, at, on(-1.0), on(1.0)))
        }
    }
}

fn soft_under(
    pen: &mut Pen,
    p: &Part,
    lines: &[Vec<P2>],
    fill: Option<Paint>,
    [_, _, w, h]: Frame,
) {
    let side = w.min(h);
    if p.shade > 0.0 {
        let by = (side * 0.16).clamp(10.0, 60.0);
        pen.apart(|pen| {
            pen.shift(0.0, by * 0.45);
            pen.shape(
                lines,
                Edge::soft(by),
                Paint::from(NIGHT).thin(0.42 * p.shade * pen.darkness()),
            );
        });
    }
    if let Some(c) = fill.filter(|_| p.glow > 0.0) {
        let by = (side * 0.2).clamp(12.0, 80.0);
        pen.shape(
            lines,
            Edge::soft(by),
            Paint {
                from: [0.0; 2],
                to: [0.0; 2],
                ..c
            }
            .thin(0.8 * p.glow),
        );
    }
}

fn boxed(pen: &mut Pen, p: &Part, l: &Live, at: Frame, fill: Option<Paint>) {
    let [x, y, w, h] = at;
    let on = [x, y, x + w, y + h];
    let round = l.or(&p.round, 0.0);
    if p.shade > 0.0 {
        let by = (w.min(h) * 0.16).clamp(12.0, 46.0);
        pen.shade(on, round, by, by * 0.5, 0.36 * p.shade);
    }
    if let Some(c) = fill.filter(|_| p.glow > 0.0) {
        let by = (w.min(h) * 0.3).clamp(14.0, 90.0);
        let soft = Paint {
            from: [0.0; 2],
            to: [0.0; 2],
            ..c
        }
        .thin(0.7 * p.glow);
        pen.boxed(on, round, Edge::soft(by), soft);
    }
    if let Some(c) = fill {
        pen.boxed(on, round, Edge::soft(l.or(&p.soft, 0.0)), c);
    }
}

// An oval with soft edges is a round one that is pressed flat.
fn soft_oval(pen: &mut Pen, [x, y, w, h]: Frame, soft: f32, c: Paint) {
    let (r, flat) = (w / 2.0, h / w.max(1e-3));
    let mid = [x + r, y + h / 2.0];
    let own = |p: [f32; 2]| [p[0] - mid[0], (p[1] - mid[1]) / flat.max(1e-3)];
    let c = Paint {
        from: own(c.from),
        to: own(c.to),
        ..c
    };
    pen.apart(|pen| {
        pen.shift(mid[0], mid[1]);
        pen.scale(1.0, flat);
        pen.boxed([-r, -r, r, r], r, Edge::soft(soft), c);
    });
}

// Boxes, ovals, lines, paths and links.
pub fn shape(pen: &mut Pen, p: &Part, l: &Live, places: &Places, drawn: f32) {
    let at = frame(p, l);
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
        Kind::Box if whole => {
            boxed(pen, p, l, at, fill);
            if let Some((c, a)) = line {
                pen.frame(
                    [x, y, x + w, y + h],
                    l.or(&p.round, 0.0),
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
                soft_under(pen, p, &lines, fill, at);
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
        Kind::Oval if (w - h).abs() < 1e-3 && whole => {
            let round = Part {
                round: Some((w / 2.0).into()),
                ..p.clone()
            };
            boxed(pen, &round, l, at, fill);
            if let Some((c, a)) = line {
                pen.ring(mid, w / 2.0, wide, Paint::from(c).thin(a));
            }
            return;
        }
        _ => {}
    }
    let lines = outline(p, l, places, fine);
    if !matches!(p.kind, Kind::Line | Kind::Link) || p.fill.is_some() {
        soft_under(pen, p, &lines, fill, at);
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
    let usual = Fill::One("ink".into());
    let said = p.fill.as_ref().unwrap_or(&usual);
    let Some(c) = paint(l, said, at) else { return };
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
