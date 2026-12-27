use crate::export::looks::core::space::Mat;

// Moves, turns, scales and leans: x' = (a x + c y + e) / w and y' = (b x + d y + f) / w with
// w = g x + h y + 1, in the order a to h. Without g and h nothing is nearer than the rest.
pub type Turn = [f32; 8];

pub const STILL: Turn = flat([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

pub const fn flat([a, b, c, d, e, f]: [f32; 6]) -> Turn {
    [a, b, c, d, e, f, 0.0, 0.0]
}

const LEAST: f32 = 1e-6;

pub fn after(m: &Turn, n: &Turn) -> Turn {
    let w = m[6] * n[4] + m[7] * n[5] + 1.0;
    let k = if w.abs() < LEAST {
        LEAST.copysign(w)
    } else {
        w
    };
    [
        m[0] * n[0] + m[2] * n[1] + m[4] * n[6],
        m[1] * n[0] + m[3] * n[1] + m[5] * n[6],
        m[0] * n[2] + m[2] * n[3] + m[4] * n[7],
        m[1] * n[2] + m[3] * n[3] + m[5] * n[7],
        m[0] * n[4] + m[2] * n[5] + m[4],
        m[1] * n[4] + m[3] * n[5] + m[5],
        m[6] * n[0] + m[7] * n[1] + n[6],
        m[6] * n[2] + m[7] * n[3] + n[7],
    ]
    .map(|v| v / k)
}

pub fn undo(m: &Turn) -> Turn {
    if m[6] != 0.0 || m[7] != 0.0 {
        return of(&crate::export::looks::core::space::invert(&whole(m)));
    }
    let det = m[0] * m[3] - m[1] * m[2];
    let k = if det.abs() < 1e-12 { 0.0 } else { 1.0 / det };
    let (a, b, c, d) = (m[3] * k, -m[1] * k, -m[2] * k, m[0] * k);
    flat([a, b, c, d, -(a * m[4] + c * m[5]), -(b * m[4] + d * m[5])])
}

pub fn whole(m: &Turn) -> Mat {
    let [a, b, c, d, e, f, g, h] = m.map(|v| v as f64);
    [[a, c, e], [b, d, f], [g, h, 1.0]]
}

pub fn of(m: &Mat) -> Turn {
    let w = m[2][2];
    let least = LEAST as f64;
    let k = if w.abs() < least {
        least.copysign(w)
    } else {
        w
    };
    let v = |r: usize, c: usize| (m[r][c] / k) as f32;
    [
        v(0, 0),
        v(1, 0),
        v(0, 1),
        v(1, 1),
        v(0, 2),
        v(1, 2),
        v(2, 0),
        v(2, 1),
    ]
}

// How far away a point is, next to 1 where the shape has its own middle. Zero is where the eye is.
pub fn away(m: &Turn, [x, y]: [f32; 2]) -> f32 {
    m[6] * x + m[7] * y + 1.0
}

pub fn put(m: &Turn, [x, y]: [f32; 2]) -> [f32; 2] {
    let w = away(m, [x, y]);
    [
        (m[0] * x + m[2] * y + m[4]) / w,
        (m[1] * x + m[3] * y + m[5]) / w,
    ]
}
