use crate::export::looks::core::space::{clamp01, mix, within, P2};
use crate::export::looks::core::state::{Card, Now, State};

type Ink = Vec<[f32; 4]>;

fn length(a: P2, b: P2) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

// A stroke through these points. It is drawn between `from` and `to` of the whole drawing;
// a first point without width lifts the pen.
fn line(points: &[P2], wide: impl Fn(f32) -> f32, from: f32, to: f32) -> Ink {
    let all: f32 = points.windows(2).map(|w| length(w[0], w[1])).sum();
    let mut sum = 0.0;
    let mut out = Vec::with_capacity(points.len());
    for (i, p) in points.iter().enumerate() {
        if i > 0 {
            sum += length(points[i - 1], *p);
        }
        let q = sum / all.max(1e-3);
        let w = if i == 0 && from > 0.0 { 0.0 } else { wide(q) };
        out.push([p[0], p[1], w, mix(from, to, q)]);
    }
    out
}

fn bend(a: P2, b: P2, c: P2, d: P2, n: usize) -> Vec<P2> {
    let at = |i: usize| {
        let t = i as f32 / (n - 1) as f32;
        let u = 1.0 - t;
        let f = |k: usize| {
            u * u * u * a[k] + 3.0 * u * u * t * b[k] + 3.0 * u * t * t * c[k] + t * t * t * d[k]
        };
        [f(0), f(1)]
    };
    (0..n).map(at).collect()
}

fn ring(r: [f32; 4]) -> Ink {
    let (cx, cy) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
    let rx = (r[2] - r[0]) * 0.54 + 42.0;
    let ry = (r[3] - r[1]) * 0.55 + 32.0;
    let at = |i: usize| {
        let q = i as f32 / 37.0;
        let a = -2.2 + q * 7.25;
        let k = 1.0 + 0.055 * (a * 0.9 + 0.6).sin() + q * 0.05;
        [cx + a.cos() * rx * k, cy + a.sin() * ry * k]
    };
    let points: Vec<P2> = (0..38).map(at).collect();
    line(&points, |q| 3.6 + 2.6 * (q * 2.6).sin(), 0.0, 1.0)
}

fn frame(r: [f32; 4]) -> Ink {
    let [x0, y0, x1, y1] = [r[0] - 16.0, r[1] - 16.0, r[2] + 15.0, r[3] + 17.0];
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let points = [
        [x0 + 16.0, y0 + 2.0],
        [cx, y0 - 1.0],
        [x1 - 1.0, y0 + 3.0],
        [x1 + 2.0, cy + 4.0],
        [x1 - 2.0, y1],
        [cx, y1 + 3.0],
        [x0 - 1.0, y1 - 1.0],
        [x0 - 4.0, cy + 2.0],
        [x0 + 1.0, y0 - 5.0],
        [x0 + 32.0, y0 - 6.0],
    ];
    line(&points, |q| 4.0 + 1.6 * (q * 3.0).sin(), 0.0, 1.0)
}

fn under(r: [f32; 4]) -> Ink {
    let (x0, x1, y) = (r[0] - 22.0, r[2] + 28.0, r[3] + 18.0);
    let at = |q: f32, d: f32| [mix(x0, x1, q), y + d];
    let mut points = bend(
        at(0.0, 2.0),
        at(0.27, -8.0),
        at(0.66, -6.0),
        at(1.0, -1.0),
        18,
    );
    points.extend(bend(
        at(1.0, -1.0),
        at(0.77, 4.0),
        at(0.38, 8.0),
        at(0.13, 16.0),
        16,
    ));
    line(&points, |q| 4.0 + 2.0 * (q * 3.0).sin(), 0.0, 1.0)
}

fn drawn(n: &Now, ink: Ink, p: f32) -> State {
    let k = mix(0.4, 1.6, n.o.amount("wide"));
    let pts = ink.into_iter().map(|[x, y, w, a]| [x, y, w * k, a]);
    State {
        pts: pts.collect(),
        p,
        a: 1.0 - n.c.smooth(2.95, 3.4),
        ..State::default()
    }
}

pub fn circle(n: &Now) -> State {
    let r = n.part(310.0, 64.0);
    let ink = match n.o.pick("shape") {
        1 => frame(r),
        2 => under(r),
        _ => ring(r),
    };
    drawn(n, ink, n.c.smooth(0.1, 1.1))
}

// The two short strokes of an arrow's head, from its tip outwards. `a` is where the shaft comes from.
fn head(tip: P2, a: f32, from: f32) -> Ink {
    let one = |i: usize| {
        let d = a + [-0.62, 0.62][i];
        let end = [tip[0] + 62.0 * d.cos(), tip[1] + 62.0 * d.sin()];
        let from = from + i as f32 * 0.1;
        line(&[tip, end], |_| 5.2, from, from + 0.1)
    };
    [one(0), one(1)].concat()
}

const LOOP: [[f32; 2]; 10] = [
    [0.0, 0.0],
    [0.136, -0.209],
    [0.41, -0.35],
    [0.564, -0.151],
    [0.69, 0.027],
    [0.444, 0.188],
    [0.345, 0.01],
    [0.246, -0.196],
    [0.70, -0.187],
    [1.0, 0.0],
];

// It points at the box from the side where the window has the most room.
pub fn arrow(n: &Now) -> State {
    let r = n.part(120.0, 60.0);
    let (c, m) = ([(r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0], n.mid());
    let (hw, hh) = ((r[2] - r[0]) / 2.0, (r[3] - r[1]) / 2.0);
    let far = length(c, m);
    let u = if far > 120.0 {
        [(m[0] - c[0]) / far, (m[1] - c[1]) / far]
    } else {
        [0.83, 0.557]
    };
    let edge = (hw / u[0].abs().max(1e-3)).min(hh / u[1].abs().max(1e-3)) + 20.0;
    let tip = [c[0] + u[0] * edge, c[1] + u[1] * edge];
    let long = 320.0f32.min(n.win[0] * 0.4);
    let tail = [
        within(tip[0] + u[0] * long, 40.0, n.win[0] - 40.0),
        within(tip[1] + u[1] * long, 40.0, n.win[1] - 40.0),
    ];
    let long = length(tip, tail).max(1.0);
    let e = [(tip[0] - tail[0]) / long, (tip[1] - tail[1]) / long];
    let turn = if e[0] > 0.0 { -1.0 } else { 1.0 };
    let at = |a: f32, b: f32| {
        let b = b * turn;
        [
            tail[0] + (e[0] * a - e[1] * b) * long,
            tail[1] + (e[1] * a + e[0] * b) * long,
        ]
    };
    let (points, last) = match n.o.pick("shape") {
        1 => (
            bend(at(0.0, 0.0), at(0.32, 0.02), at(0.66, 0.02), tip, 20),
            at(0.66, 0.02),
        ),
        2 => {
            let q = LOOP.map(|[a, b]| at(a, b));
            let mut all = bend(q[0], q[1], q[2], q[3], 12);
            all.extend(bend(q[3], q[4], q[5], q[6], 10).into_iter().skip(1));
            all.extend(bend(q[6], q[7], q[8], tip, 12).into_iter().skip(1));
            (all, q[8])
        }
        _ => (
            bend(at(0.0, 0.0), at(0.137, 0.205), at(0.588, 0.17), tip, 24),
            at(0.588, 0.17),
        ),
    };
    let mut ink = line(&points, |q| 4.2 + 1.8 * (q * 2.6).sin(), 0.0, 0.78);
    let back = (last[1] - tip[1]).atan2(last[0] - tip[0]);
    ink.extend(head(tip, back, 0.79));
    let p = 0.78 * n.c.smooth(0.1, 0.8) + 0.22 * n.c.smooth(0.75, 1.1);
    drawn(n, ink, clamp01(p))
}

// One stroke for every line of text in the box, at most four.
pub fn highlighter(n: &Now) -> State {
    let r = n.part(290.0, 40.0);
    let tall = r[3] - r[1];
    let rows = if tall > 64.0 {
        (tall / 38.0).round().clamp(2.0, 4.0)
    } else {
        1.0
    };
    let step = tall / rows;
    let one = |i: usize| {
        let from = 0.1 + i as f32 * 0.6;
        let y = r[1] + step * i as f32;
        Card {
            rect: [r[0] - 6.0, y + step * 0.04, r[2] + 8.0, y + step * 0.96],
            up: n.c.smooth(from, from + 0.6),
            corner: 0.0,
        }
    };
    State {
        cards: (0..rows as usize).map(one).collect(),
        a: 1.0 - n.c.smooth(4.2, 4.7),
        ..State::default()
    }
}
