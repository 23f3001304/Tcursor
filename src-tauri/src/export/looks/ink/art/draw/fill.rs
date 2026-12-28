use crate::edit::art::part::kinds::Fill;
use crate::edit::art::part::Part;
use crate::edit::art::Tone;
use crate::export::looks::core::space::{mix, P2};
use crate::export::looks::ink::art::live::Live;
use crate::export::looks::ink::art::places::Frame;
use crate::export::looks::ink::pen::paint::{Paint, NIGHT};
use crate::export::looks::ink::pen::{Edge, Pen};

// The colour that lies so far along these, from 0 to 1.
pub fn picked(all: &[Tone], at: f32) -> Tone {
    let on = at.clamp(0.0, 1.0) * all.len().saturating_sub(1) as f32;
    let i = (on.floor() as usize).min(all.len().saturating_sub(2));
    let (a, b) = (all[i], all[(i + 1).min(all.len() - 1)]);
    let q = on - i as f32;
    let tone = [0, 1, 2].map(|k| mix(a.0[k], b.0[k], q));
    (tone, mix(a.1, b.1, q))
}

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
            if let Some(at) = &s.at {
                let (tone, alpha) = picked(&all, l.num(at));
                return Some(Paint::from(tone).thin(alpha));
            }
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

pub fn soft_under(
    pen: &mut Pen,
    p: &Part,
    l: &Live,
    lines: &[Vec<P2>],
    fill: Option<Paint>,
    [_, _, w, h]: Frame,
) {
    let side = w.min(h);
    let shade = l.shade(p);
    if shade > 0.0 {
        let by = (side * 0.16).clamp(10.0, 60.0);
        pen.apart(|pen| {
            pen.shift(0.0, by * 0.45);
            pen.shape(
                lines,
                Edge::soft(by),
                Paint::from(NIGHT).thin(0.42 * shade * pen.darkness()),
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
            .thin(0.8 * p.glow * l.lit()),
        );
    }
}

pub fn boxed(pen: &mut Pen, p: &Part, l: &Live, at: Frame, round: f32, fill: Option<Paint>) {
    let [x, y, w, h] = at;
    let on = [x, y, x + w, y + h];
    let shade = l.shade(p);
    if shade > 0.0 {
        let by = (w.min(h) * 0.16).clamp(12.0, 46.0);
        pen.shade(on, round, by, by * 0.5, 0.36 * shade);
    }
    if let Some(c) = fill.filter(|_| p.glow > 0.0) {
        let by = (w.min(h) * 0.3).clamp(14.0, 90.0);
        let soft = Paint {
            from: [0.0; 2],
            to: [0.0; 2],
            ..c
        }
        .thin(0.7 * p.glow * l.lit());
        pen.boxed(on, round, Edge::soft(by), soft);
    }
    if let Some(c) = fill {
        pen.boxed(on, round, Edge::soft(l.or(&p.soft, 0.0)), c);
    }
}

// An oval with soft edges is a round one that is pressed flat.
pub fn soft_oval(pen: &mut Pen, [x, y, w, h]: Frame, soft: f32, c: Paint) {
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
