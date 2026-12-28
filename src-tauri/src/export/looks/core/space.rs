pub type Mat = [[f64; 3]; 3];
pub type P2 = [f32; 2];

pub fn clamp01(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

// INVARIANT: `clamp` ends the program when a rounding, a tiny page or an odd number of the user has turned the two
// limits around. Limits that are worked out go through this: the lower one counts then.
pub fn within(v: f32, lo: f32, hi: f32) -> f32 {
    v.min(hi).max(lo)
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn mix2(a: P2, b: P2, t: f32) -> P2 {
    [mix(a[0], b[0], t), mix(a[1], b[1], t)]
}

pub fn smooth(t: f32, a: f32, b: f32) -> f32 {
    let x = clamp01((t - a) / (b - a));
    x * x * x * (x * (x * 6.0 - 15.0) + 10.0)
}

pub fn hold(t: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    smooth(t, a, b) * (1.0 - smooth(t, c, d))
}

// Goes past the end a little and settles; `k` says how far.
pub fn over(p: f32, k: f32) -> f32 {
    1.0 + (k + 1.0) * (p - 1.0).powi(3) + k * (p - 1.0).powi(2)
}

pub fn soft(p: f32) -> f32 {
    smooth(p, 0.0, 1.0)
}

pub fn times(a: &Mat, b: &Mat) -> Mat {
    std::array::from_fn(|r| {
        std::array::from_fn(|c| a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c])
    })
}

pub fn invert(m: &Mat) -> Mat {
    let [[a, b, c], [d, e, f], [g, h, i]] = *m;
    let (x, y, z) = (e * i - f * h, f * g - d * i, d * h - e * g);
    let det = a * x + b * y + c * z;
    let k = if det.abs() < 1e-12 { 0.0 } else { 1.0 / det };
    [
        [x * k, (c * h - b * i) * k, (b * f - c * e) * k],
        [y * k, (a * i - c * g) * k, (c * d - a * f) * k],
        [z * k, (b * g - a * h) * k, (a * e - b * d) * k],
    ]
}

pub fn turn(rx: f32, ry: f32, rz: f32) -> Mat {
    let [a, b, c] = [rx, ry, rz].map(|v| (v as f64).to_radians());
    let y = [
        [b.cos(), 0.0, -b.sin()],
        [0.0, 1.0, 0.0],
        [b.sin(), 0.0, b.cos()],
    ];
    let x = [
        [1.0, 0.0, 0.0],
        [0.0, a.cos(), a.sin()],
        [0.0, -a.sin(), a.cos()],
    ];
    let z = [
        [c.cos(), -c.sin(), 0.0],
        [c.sin(), c.cos(), 0.0],
        [0.0, 0.0, 1.0],
    ];
    times(&z, &times(&x, &y))
}

pub fn put(m: &Mat, [x, y]: P2) -> P2 {
    let (x, y) = (x as f64, y as f64);
    let at = |r: usize| m[r][0] * x + m[r][1] * y + m[r][2];
    let w = at(2);
    [(at(0) / w) as f32, (at(1) / w) as f32]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub rx: f32,
    pub ry: f32,
    pub rz: f32,
    pub spin: f32,
    pub grow: f32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub off: f32,
    pub fov: f32,
    pub at: Option<P2>,
    pub to: Option<P2>,
}

pub const FLAT: Pose = Pose {
    rx: 0.0,
    ry: 0.0,
    rz: 0.0,
    spin: 0.0,
    grow: 1.0,
    x: 0.0,
    y: 0.0,
    z: 0.0,
    off: 0.0,
    fov: 30.0,
    at: None,
    to: None,
};

impl Default for Pose {
    fn default() -> Self {
        FLAT
    }
}

#[cfg(test)]
#[path = "space_tests.rs"]
mod tests;
