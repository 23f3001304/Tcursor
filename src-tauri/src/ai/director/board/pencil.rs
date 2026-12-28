use crate::ai::director::eyes::Frame;
use crate::export::fx::glyph::{font, put, run_width};
use crate::export::looks::ink::letters::fonts::bold;
use ab_glyph::{Font, FontRef, Glyph, PxScale, ScaleFont};
use ab_glyph_rasterizer::{point, Rasterizer};

pub type P = [f32; 2];
pub type Tone = [u8; 3];
// Left, top, right and bottom.
pub type Edges = [f32; 4];

const STEP: f32 = 12.0;

pub struct Pencil {
    pub tone: Tone,
    pub wide: f32,
    pub much: f32,
    // How far the hand leaves the line.
    pub loose: f32,
}

pub struct Paper {
    pub on: Frame,
    pub inside: Edges,
}

fn cut(shape: Vec<P>, axis: usize, at: f32, upper: bool) -> Vec<P> {
    let keeps = |p: &P| (p[axis] <= at) == upper || p[axis] == at;
    let mut out = Vec::with_capacity(shape.len() + 2);
    for (i, b) in shape.iter().enumerate() {
        let a = &shape[(i + shape.len() - 1) % shape.len()];
        if keeps(a) != keeps(b) {
            let k = (at - a[axis]) / (b[axis] - a[axis]);
            let other = a[1 - axis] + (b[1 - axis] - a[1 - axis]) * k;
            out.push(if axis == 0 { [at, other] } else { [other, at] });
        }
        if keeps(b) {
            out.push(*b);
        }
    }
    out
}

fn turned(shape: &[P]) -> f32 {
    let next = |i: usize| shape[(i + 1) % shape.len()];
    let all = shape.iter().enumerate();
    all.map(|(i, a)| a[0] * next(i)[1] - next(i)[0] * a[1])
        .sum()
}

// A line as a hand draws it: nearly straight, the same every time.
fn by_hand(points: &[P], loose: f32, seed: f32) -> Vec<P> {
    let mut out = Vec::new();
    let mut far = 0.0f32;
    for pair in points.windows(2) {
        let ([x0, y0], [x1, y1]) = (pair[0], pair[1]);
        let long = (x1 - x0).hypot(y1 - y0);
        if long < 1e-3 {
            continue;
        }
        let side = [(y0 - y1) / long, (x1 - x0) / long];
        let n = (long / STEP).ceil();
        for i in 0..=n as usize {
            let k = i as f32 / n;
            let s = far + long * k;
            let off = (s * 0.031 + seed).sin() * 0.7 + (s * 0.013 + seed * 2.3).sin();
            let off = off * loose;
            out.push([
                x0 + (x1 - x0) * k + side[0] * off,
                y0 + (y1 - y0) * k + side[1] * off,
            ]);
        }
        far += long;
    }
    out
}

impl Paper {
    pub fn new(w: u32, h: u32, tone: Tone) -> Self {
        Self {
            on: Frame::flat(w, h, [tone[2], tone[1], tone[0]]),
            inside: [0.0, 0.0, w as f32, h as f32],
        }
    }

    // Draws only within a part of it.
    pub fn within(&mut self, part: Edges, draw: impl FnOnce(&mut Self)) {
        let was = self.inside;
        self.inside = [
            part[0].max(was[0]),
            part[1].max(was[1]),
            part[2].min(was[2]),
            part[3].min(was[3]),
        ];
        draw(self);
        self.inside = was;
    }

    fn shapes(&mut self, all: &[Vec<P>], tone: Tone, much: f32) {
        let [l, t, r, b] = self.inside;
        let (l, t) = (l.floor(), t.floor());
        let (w, h) = ((r.ceil() - l).max(0.0), (b.ceil() - t).max(0.0));
        if w < 1.0 || h < 1.0 {
            return;
        }
        let mut ink = Rasterizer::new(w as usize, h as usize);
        for shape in all {
            let mut s = shape.clone();
            for (axis, at, upper) in [
                (0, l, false),
                (0, l + w, true),
                (1, t, false),
                (1, t + h, true),
            ] {
                s = cut(s, axis, at, upper);
            }
            if s.len() < 3 {
                continue;
            }
            for i in 0..s.len() {
                let (a, b) = (s[i], s[(i + 1) % s.len()]);
                ink.draw_line(point(a[0] - l, a[1] - t), point(b[0] - l, b[1] - t));
            }
        }
        let on = &mut self.on;
        ink.for_each_pixel_2d(|x, y, full| {
            let (x, y) = (x as i32 + l as i32, y as i32 + t as i32);
            put(&mut on.px, on.w, on.h, x, y, tone, full.min(1.0) * much);
        });
    }

    pub fn fill(&mut self, shape: &[P], tone: Tone, much: f32) {
        self.shapes(&[shape.to_vec()], tone, much);
    }

    pub fn line(&mut self, points: &[P], p: &Pencil, seed: f32) {
        let hand = by_hand(points, p.loose, seed);
        let half = p.wide * 0.5;
        let quads: Vec<Vec<P>> = hand
            .windows(2)
            .filter_map(|w| {
                let ([x0, y0], [x1, y1]) = (w[0], w[1]);
                let long = (x1 - x0).hypot(y1 - y0);
                (long > 1e-3).then(|| {
                    let (dx, dy) = ((x1 - x0) / long * half, (y1 - y0) / long * half);
                    let (x0, y0, x1, y1) =
                        (x0 - dx * 0.5, y0 - dy * 0.5, x1 + dx * 0.5, y1 + dy * 0.5);
                    let mut q = vec![
                        [x0 - dy, y0 + dx],
                        [x1 - dy, y1 + dx],
                        [x1 + dy, y1 - dx],
                        [x0 + dy, y0 - dx],
                    ];
                    if turned(&q) < 0.0 {
                        q.reverse();
                    }
                    q
                })
            })
            .collect();
        self.shapes(&quads, p.tone, p.much);
    }

    pub fn dashes(&mut self, points: &[P], p: &Pencil, seed: f32) {
        let hand = by_hand(points, p.loose, seed);
        for part in hand.chunks(3).filter(|c| c.len() > 1) {
            let own = Pencil { loose: 0.0, ..*p };
            self.line(&part[..2], &own, seed);
        }
    }

    pub fn arrow(&mut self, a: P, b: P, p: &Pencil) {
        let long = (b[0] - a[0]).hypot(b[1] - a[1]);
        if long < 4.0 {
            return;
        }
        let (dx, dy) = ((b[0] - a[0]) / long, (b[1] - a[1]) / long);
        let (far, out) = ((p.wide * 5.0).min(long * 0.6), p.wide * 2.6);
        let end = |s: f32| {
            [
                b[0] - dx * far - dy * out * s,
                b[1] - dy * far + dx * out * s,
            ]
        };
        self.line(&[a, b], p, a[0]);
        self.fill(&[b, end(1.0), end(-1.0)], p.tone, p.much);
    }

    // A line of writing. `at` is where it begins, on its base line.
    pub fn write(&mut self, f: &FontRef, at: P, px: f32, text: &str, tone: Tone, much: f32) {
        let ([l, t, r, b], sized) = (self.inside, f.as_scaled(PxScale::from(px)));
        let (on, mut x) = (&mut self.on, at[0]);
        for c in text.chars() {
            let id = f.glyph_id(c);
            let g: Glyph = id.with_scale_and_position(px, ab_glyph::point(x, at[1]));
            let drawn = f.outline_glyph(g);
            if let Some(g) = drawn {
                let from = g.px_bounds().min;
                g.draw(|gx, gy, full| {
                    let (x, y) = (from.x + gx as f32, from.y + gy as f32);
                    if x >= l && x < r && y >= t && y < b {
                        put(
                            &mut on.px,
                            on.w,
                            on.h,
                            x as i32,
                            y as i32,
                            tone,
                            full * much,
                        );
                    }
                });
            }
            x += sized.h_advance(id);
        }
    }

    // Small letters of a note.
    pub fn note(&mut self, at: P, px: f32, text: &str, tone: Tone) {
        if let Some(f) = font() {
            self.write(&f, at, px, text, tone, 1.0);
        }
    }

    // Large letters that fill a box as far as their lines go.
    pub fn letters(&mut self, [l, t, r, b]: Edges, text: &str, tone: Tone, much: f32) {
        let Some(f) = bold() else { return };
        let lines: Vec<&str> = text.lines().collect();
        let widths = lines.iter().map(|s| run_width(f, 100.0, s) / 100.0);
        let longest = widths.fold(0.1, f32::max);
        let n = lines.len().max(1) as f32;
        let px = ((b - t) / n).min((r - l) / longest).max(3.0);
        let top = t + ((b - t) - px * n) * 0.5;
        for (i, s) in lines.iter().enumerate() {
            self.write(f, [l, top + px * (i as f32 + 0.8)], px, s, tone, much);
        }
    }
}

pub fn width(text: &str, px: f32) -> f32 {
    font().map_or(0.0, |f| run_width(&f, px, text))
}

pub fn wrapped(text: &str, px: f32, wide: f32, most: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        let longer = lines.last().map(|l| format!("{l} {word}"));
        match longer.filter(|l| width(l, px) <= wide) {
            Some(l) => *lines.last_mut().expect("there is a last one") = l,
            None if lines.len() == most => {
                lines
                    .last_mut()
                    .expect("there is a last one")
                    .push_str(" ...");
                break;
            }
            None => lines.push(word.to_string()),
        }
    }
    lines
}

pub fn oval([l, t, r, b]: Edges) -> Vec<P> {
    let n = 48;
    let one = |i: i32| {
        let (s, c) = (i as f32 / n as f32 * std::f32::consts::TAU).sin_cos();
        [
            (l + r) * 0.5 + (r - l) * 0.5 * c,
            (t + b) * 0.5 + (b - t) * 0.5 * s,
        ]
    };
    (0..=n).map(one).collect()
}

pub fn frame([l, t, r, b]: Edges) -> Vec<P> {
    vec![[l, t], [r, t], [r, b], [l, b], [l, t]]
}
