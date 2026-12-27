pub mod read;
mod signs;

pub type P = [f32; 2];
// a, b, c, d, e, f as in an SVG: x' = a x + c y + e, y' = b x + d y + f.
pub type Matrix = [f32; 6];
pub const SAME: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

pub fn put(m: &Matrix, [x, y]: P) -> P {
    [m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]]
}

pub fn after(m: &Matrix, n: &Matrix) -> Matrix {
    let [x, y] = put(m, [n[4], n[5]]);
    [
        m[0] * n[0] + m[2] * n[1],
        m[1] * n[0] + m[3] * n[1],
        m[0] * n[2] + m[2] * n[3],
        m[1] * n[2] + m[3] * n[3],
        x,
        y,
    ]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Piece {
    Line(P),
    Curve(P, P, P),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Contour {
    pub start: P,
    pub pieces: Vec<Piece>,
    pub closed: bool,
}

// An outline made of lines and curves, as the `d` of an SVG path says it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outline(pub Vec<Contour>);

const MOST: usize = 48;

fn between(a: P, b: P, t: f32) -> P {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

fn on_curve(a: P, [b, c, d]: [P; 3], t: f32) -> P {
    let (p, q, r) = (between(a, b, t), between(b, c, t), between(c, d, t));
    between(between(p, q, t), between(q, r, t), t)
}

impl Contour {
    // Straight pieces that lie no further than `by` from the curves.
    pub fn flat(&self, by: f32) -> Vec<P> {
        let (mut out, mut at) = (vec![self.start], self.start);
        for p in &self.pieces {
            match *p {
                Piece::Line(to) => {
                    out.push(to);
                    at = to;
                }
                Piece::Curve(b, c, d) => {
                    let bend = |a: P, b: P, c: P| {
                        (a[0] - 2.0 * b[0] + c[0]).hypot(a[1] - 2.0 * b[1] + c[1])
                    };
                    let most = bend(at, b, c).max(bend(b, c, d)) * 0.75;
                    let n = (most / by.max(1e-4)).sqrt().ceil().clamp(1.0, MOST as f32) as usize;
                    out.extend((1..=n).map(|i| on_curve(at, [b, c, d], i as f32 / n as f32)));
                    at = d;
                }
            }
        }
        let far = (at[0] - self.start[0]).abs() + (at[1] - self.start[1]).abs();
        if self.closed && far > 1e-3 {
            out.push(self.start);
        }
        out
    }

    // The same the other way round.
    pub fn reversed(&self) -> Contour {
        let mut ends = vec![self.start];
        ends.extend(self.pieces.iter().map(|p| match *p {
            Piece::Line(a) | Piece::Curve(_, _, a) => a,
        }));
        let back = self.pieces.iter().enumerate().rev();
        let pieces = back.map(|(i, p)| match *p {
            Piece::Line(_) => Piece::Line(ends[i]),
            Piece::Curve(a, b, _) => Piece::Curve(b, a, ends[i]),
        });
        Contour {
            start: *ends.last().unwrap_or(&self.start),
            pieces: pieces.collect(),
            closed: self.closed,
        }
    }

    fn moved(&self, m: &Matrix) -> Contour {
        let piece = |p: &Piece| match *p {
            Piece::Line(a) => Piece::Line(put(m, a)),
            Piece::Curve(a, b, c) => Piece::Curve(put(m, a), put(m, b), put(m, c)),
        };
        Contour {
            start: put(m, self.start),
            pieces: self.pieces.iter().map(piece).collect(),
            closed: self.closed,
        }
    }
}

fn said(v: f32) -> String {
    let v = (v * 100.0).round() / 100.0;
    format!("{}", if v == 0.0 { 0.0 } else { v })
}

impl Outline {
    pub fn moved(&self, m: &Matrix) -> Outline {
        Outline(self.0.iter().map(|c| c.moved(m)).collect())
    }

    pub fn flat(&self, by: f32) -> Vec<Vec<P>> {
        self.0.iter().map(|c| c.flat(by)).collect()
    }

    // Left, top, right and bottom of what it covers.
    pub fn bounds(&self) -> Option<[f32; 4]> {
        let all = self.flat(0.2).into_iter().flatten();
        all.fold(None, |b: Option<[f32; 4]>, [x, y]| {
            let b = b.unwrap_or([x, y, x, y]);
            Some([b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)])
        })
    }

    pub fn write(&self) -> String {
        let pair = |p: P| format!("{} {}", said(p[0]), said(p[1]));
        let mut out = String::new();
        for c in &self.0 {
            out += &format!("M{}", pair(c.start));
            for p in &c.pieces {
                out += &match *p {
                    Piece::Line(a) => format!("L{}", pair(a)),
                    Piece::Curve(a, b, c) => format!("C{} {} {}", pair(a), pair(b), pair(c)),
                };
            }
            if c.closed {
                out.push('Z');
            }
        }
        out
    }
}

#[cfg(test)]
#[path = "shape_tests.rs"]
mod tests;
