use super::signs::Words;
use super::{Contour, Outline, Piece, P};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const MAX_D: usize = 40_000;
const MOST_PIECES: usize = 4000;

struct Maker {
    out: Vec<Contour>,
    at: P,
    // The last point that led a curve, for the smooth ones.
    led: Option<(char, P)>,
}

impl Maker {
    fn add(&mut self, p: Piece) {
        let ended = self.out.last().is_none_or(|c| c.closed);
        if ended {
            self.begin(self.at);
        }
        if let Some(c) = self.out.last_mut() {
            c.pieces.push(p);
        }
        self.at = match p {
            Piece::Line(a) | Piece::Curve(_, _, a) => a,
        };
    }

    fn begin(&mut self, at: P) {
        self.at = at;
        self.out.push(Contour {
            start: at,
            ..Contour::default()
        });
    }

    fn mirrored(&self, kind: char) -> P {
        match self.led {
            Some((k, p)) if k == kind => [2.0 * self.at[0] - p[0], 2.0 * self.at[1] - p[1]],
            _ => self.at,
        }
    }

    fn quad(&mut self, b: P, c: P) {
        let a = self.at;
        let part = |p: P, i: usize| p[i] + (b[i] - p[i]) * 2.0 / 3.0;
        let (one, two) = ([part(a, 0), part(a, 1)], [part(c, 0), part(c, 1)]);
        self.add(Piece::Curve(one, two, c));
        self.led = Some(('q', b));
    }

    // An arc as curves, each of them no more than a quarter.
    fn arc(&mut self, [rx, ry]: P, turn: f32, large: bool, right: bool, to: P) {
        let from = self.at;
        let (mut rx, mut ry) = (rx.abs(), ry.abs());
        if rx < 1e-6 || ry < 1e-6 || from == to {
            return self.add(Piece::Line(to));
        }
        let (s, c) = turn.to_radians().sin_cos();
        let (dx, dy) = ((from[0] - to[0]) / 2.0, (from[1] - to[1]) / 2.0);
        let (x, y) = (c * dx + s * dy, -s * dx + c * dy);
        let over = (x / rx).powi(2) + (y / ry).powi(2);
        if over > 1.0 {
            (rx, ry) = (rx * over.sqrt(), ry * over.sqrt());
        }
        let below = (rx * y).powi(2) + (ry * x).powi(2);
        let k = (((rx * ry).powi(2) - below) / below.max(1e-12))
            .max(0.0)
            .sqrt();
        let k = if large == right { -k } else { k };
        let (mx, my) = (k * rx * y / ry, -k * ry * x / rx);
        let mid = [
            c * mx - s * my + (from[0] + to[0]) / 2.0,
            s * mx + c * my + (from[1] + to[1]) / 2.0,
        ];
        let a0 = ((y - my) / ry).atan2((x - mx) / rx);
        let a1 = ((-y - my) / ry).atan2((-x - mx) / rx);
        let mut all = a1 - a0;
        if right && all < 0.0 {
            all += TAU;
        } else if !right && all > 0.0 {
            all -= TAU;
        }
        let n = (all.abs() / FRAC_PI_2 - 1e-3).ceil().max(1.0);
        let step = all / n;
        let lead = 4.0 / 3.0 * (step / 4.0).tan();
        let on = |u: f32, v: f32| {
            let (u, v) = (u * rx, v * ry);
            [mid[0] + c * u - s * v, mid[1] + s * u + c * v]
        };
        for i in 0..n as usize {
            let (a, b) = (a0 + step * i as f32, a0 + step * (i + 1) as f32);
            let ((sa, ca), (sb, cb)) = (a.sin_cos(), b.sin_cos());
            let end = if i + 1 == n as usize { to } else { on(cb, sb) };
            let one = on(ca - lead * sa, sa + lead * ca);
            let two = on(cb + lead * sb, sb - lead * cb);
            self.add(Piece::Curve(one, two, end));
        }
    }
}

// An oval and a box with round corners as outlines.
pub fn oval([x, y]: P, [rx, ry]: P) -> Outline {
    let mut m = Maker {
        out: Vec::new(),
        at: [0.0; 2],
        led: None,
    };
    m.begin([x, y - ry]);
    m.arc([rx, ry], 0.0, false, true, [x, y + ry]);
    m.arc([rx, ry], 0.0, false, true, [x, y - ry]);
    m.out[0].closed = true;
    Outline(m.out)
}

pub fn wedge([x, y]: P, [outer, inner]: [f32; 2], from: f32, to: f32) -> Outline {
    let to = to.min(from + TAU - 1e-3);
    let on = |a: f32, r: f32| [x + a.sin() * r, y - a.cos() * r];
    let mut m = Maker {
        out: Vec::new(),
        at: [0.0; 2],
        led: None,
    };
    let large = to - from > PI;
    m.begin(on(from, outer));
    m.arc([outer; 2], 0.0, large, true, on(to, outer));
    m.add(Piece::Line(on(to, inner)));
    if inner > 1e-3 {
        m.arc([inner; 2], 0.0, large, false, on(from, inner));
    }
    m.out[0].closed = true;
    Outline(m.out)
}

// Reads the `d` of an SVG path.
pub fn read(d: &str) -> Result<Outline, String> {
    if d.len() > MAX_D {
        return Err(format!("it is longer than {MAX_D} letters"));
    }
    let mut w = Words { rest: d };
    let mut m = Maker {
        out: Vec::new(),
        at: [0.0; 2],
        led: None,
    };
    let mut kind = None;
    let mut count = 0;
    loop {
        w.skip();
        if w.rest.is_empty() {
            break;
        }
        let new = w.letter();
        kind = new.or(kind);
        let Some(k) = kind else {
            return Err("it has to begin with M".into());
        };
        if m.out.is_empty() && !matches!(k, 'M' | 'm') {
            return Err("it has to begin with M".into());
        }
        count += 1;
        if count > MOST_PIECES {
            return Err(format!("it has more than {MOST_PIECES} pieces"));
        }
        let off = if k.is_ascii_lowercase() {
            m.at
        } else {
            [0.0; 2]
        };
        let pair = |w: &mut Words| -> Result<P, String> {
            let (x, y) = (w.number()?, w.number()?);
            Ok([x + off[0], y + off[1]])
        };
        let led = m.led.take();
        match k.to_ascii_uppercase() {
            'M' => {
                let at = pair(&mut w)?;
                m.begin(at);
                // More pairs after the first one are lines.
                kind = Some(if k == 'm' { 'l' } else { 'L' });
            }
            'L' => {
                let to = pair(&mut w)?;
                m.add(Piece::Line(to));
            }
            'H' => {
                let x = w.number()? + off[0];
                m.add(Piece::Line([x, m.at[1]]));
            }
            'V' => {
                let y = w.number()? + off[1];
                m.add(Piece::Line([m.at[0], y]));
            }
            'C' => {
                let (a, b, c) = (pair(&mut w)?, pair(&mut w)?, pair(&mut w)?);
                m.add(Piece::Curve(a, b, c));
                m.led = Some(('c', b));
            }
            'S' => {
                m.led = led;
                let (a, b, c) = (m.mirrored('c'), pair(&mut w)?, pair(&mut w)?);
                m.add(Piece::Curve(a, b, c));
                m.led = Some(('c', b));
            }
            'Q' => {
                let (b, c) = (pair(&mut w)?, pair(&mut w)?);
                m.quad(b, c);
            }
            'T' => {
                m.led = led;
                let (b, c) = (m.mirrored('q'), pair(&mut w)?);
                m.quad(b, c);
            }
            'A' => {
                let r = [w.number()?, w.number()?];
                let turn = w.number()?;
                let (large, right) = (w.switch()?, w.switch()?);
                let to = pair(&mut w)?;
                m.arc(r, turn, large, right, to);
            }
            'Z' => {
                if let Some(c) = m.out.last_mut() {
                    c.closed = true;
                    m.at = c.start;
                }
                if new.is_none() || w.more() {
                    return Err("after Z a new letter has to follow".into());
                }
            }
            _ => return Err(format!("\"{k}\" is no letter of a path")),
        }
    }
    m.out.retain(|c| !c.pieces.is_empty());
    match m.out.is_empty() {
        true => Err("it draws nothing".into()),
        false => Ok(Outline(m.out)),
    }
}
