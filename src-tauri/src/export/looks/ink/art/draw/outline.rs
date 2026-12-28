use super::line::{link, point, rounded};
use super::way::{band, way};
use crate::edit::art::part::kinds::Kind;
use crate::edit::art::part::Part;
use crate::edit::art::shape::read::{oval, wedge};
use crate::export::looks::core::space::P2;
use crate::export::looks::ink::art::live::Live;
use crate::export::looks::ink::art::places::{frame, path, Frame, Places};
use std::f32::consts::TAU;

const LINK_ROOM: f32 = 10.0;

fn mixed(a: &[Vec<P2>], b: &[Vec<P2>], much: f32) -> Vec<Vec<P2>> {
    const POINTS: usize = 160;
    let even = |line: &Vec<P2>| -> Vec<P2> {
        (0..=POINTS)
            .map(|i| point(line, i as f32 / POINTS as f32))
            .collect()
    };
    let nothing = |of: &[Vec<P2>]| {
        of.first()
            .and_then(|l| l.first())
            .copied()
            .unwrap_or_default()
    };
    (0..a.len().max(b.len()))
        .map(|i| {
            let own = |all: &[Vec<P2>]| match all.get(i) {
                Some(line) => even(line),
                None => vec![nothing(all); POINTS + 1],
            };
            let (p, q) = (own(a), own(b));
            let one = |(p, q): (&P2, &P2)| [0, 1].map(|k| p[k] + (q[k] - p[k]) * much);
            p.iter().zip(&q).map(one).collect()
        })
        .collect()
}

// A piece of a pie in this box, from the top on clockwise. All of it is an oval.
pub fn piece([x, y, w, h]: Frame, part: f32, fine: f32) -> Vec<Vec<P2>> {
    let mid = [x + w / 2.0, y + h / 2.0];
    if part >= 1.0 {
        return oval(mid, [w / 2.0, h / 2.0]).flat(fine);
    }
    let mut lines = wedge(mid, [w / 2.0, 0.0], 0.0, part * TAU).flat(fine);
    let flat = h / w.max(1e-3);
    for p in lines.iter_mut().flatten() {
        p[1] = mid[1] + (p[1] - mid[1]) * flat;
    }
    lines
}

// An oval on its way to or from a box. Its corners are as round as is said: up to half its size, where it is an oval.
pub fn squared([x, y, w, h]: Frame, round: f32, fine: f32) -> Vec<Vec<P2>> {
    let (mid, half) = ([x + w / 2.0, y + h / 2.0], [w / 2.0, h / 2.0]);
    let much = (round / half[0].min(half[1]).max(1e-3)).clamp(0.0, 1.0);
    let on = |q: P2| {
        [0, 1].map(|i| {
            let off = q[i] - mid[i];
            mid[i] + off * much + half[i].copysign(off) * (1.0 - much)
        })
    };
    let lines = oval(mid, half).flat(fine).into_iter();
    lines
        .map(|line| line.into_iter().map(on).collect())
        .collect()
}

// The lines a part is made of, in the units around it, and whether they enclose something.
pub fn outline(p: &Part, l: &Live, places: &Places, fine: f32) -> Vec<Vec<P2>> {
    let [x, y, w, h] = frame(p, l);
    match p.kind {
        Kind::Path => {
            let Some(o) = path(&p.d) else {
                return Vec::new();
            };
            let b = o.bounds().unwrap_or_default();
            let k = [
                if p.w.is_some() {
                    w / (b[2] - b[0]).max(1e-3)
                } else {
                    1.0
                },
                if p.h.is_some() {
                    h / (b[3] - b[1]).max(1e-3)
                } else {
                    1.0
                },
            ];
            // A small drawing that is made large is cut as finely as it is seen.
            let fine = fine / k[0].max(k[1]).max(1e-3);
            let mut lines = o.flat(fine);
            if let Some(into) = path(&p.into).filter(|_| p.morph.is_some()) {
                let much = l.or(&p.morph, 0.0).clamp(0.0, 1.0);
                lines = match much {
                    m if m <= 0.0 => lines,
                    m if m >= 1.0 => into.flat(fine),
                    m => mixed(&lines, &into.flat(fine), m),
                };
            }
            let on = |q: P2| [x + (q[0] - b[0]) * k[0], y + (q[1] - b[1]) * k[1]];
            lines
                .into_iter()
                .map(|line| line.into_iter().map(on).collect())
                .collect()
        }
        Kind::Line => {
            let (dx, dy) = (l.or(&p.x, 0.0), l.or(&p.y, 0.0));
            let on = |q: P2| [q[0] + dx, q[1] + dy];
            if p.band() {
                let all = band(p, l, false);
                let back = all.iter().rev().map(|both| on(both[1]));
                return vec![all.iter().map(|both| on(both[0])).chain(back).collect()];
            }
            let line: Vec<P2> = way(p, l).into_iter().map(on).collect();
            match p.curve.is_empty() {
                false => vec![line],
                true => vec![rounded(&line, l.or(&p.round, 0.0))],
            }
        }
        Kind::Oval => oval([x + w / 2.0, y + h / 2.0], [w / 2.0, h / 2.0]).flat(fine),
        Kind::Box => {
            let r = l.or(&p.round, 0.0).min(w / 2.0).min(h / 2.0).max(0.01);
            let c = [[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
            let top = [x + w / 2.0, y];
            vec![rounded(&[top, c[1], c[2], c[3], c[0], top], r)]
        }
        Kind::Link => {
            let found = |id: &str| places.get(id).map(|f| f.1);
            let own = places.get(&p.id).map_or([0.0; 2], |f| f.2);
            let (Some(a), Some(b)) = (found(&p.from), found(&p.to)) else {
                return Vec::new();
            };
            let line = link(a, b, p.bend, LINK_ROOM);
            let on = |q: P2| [q[0] - own[0] + x, q[1] - own[1] + y];
            vec![line.into_iter().map(on).collect()]
        }
        _ => Vec::new(),
    }
}

// Where a part that rides on another one's line is now, in the units around it.
pub fn riding(p: &Part, l: &Live, places: &Places) -> Option<P2> {
    let (on, _, from) = places.get(&p.along)?;
    // On a band it rides along the first edge.
    let first = || Part {
        curve: on.curve[..2].to_vec(),
        ..Part::clone(on)
    };
    let lines = match on.band() {
        true => outline(&first(), l, places, 0.5),
        false => outline(on, l, places, 0.5),
    };
    let own = places.get(&p.id).map_or([0.0; 2], |f| f.2);
    let at = point(lines.first()?, l.or(&p.way, 0.0));
    Some([at[0] + from[0] - own[0], at[1] + from[1] - own[1]])
}

#[cfg(test)]
#[path = "outline_tests.rs"]
mod tests;
