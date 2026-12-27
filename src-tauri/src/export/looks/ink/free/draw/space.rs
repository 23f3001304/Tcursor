use crate::export::looks::ink::free::act::at::*;
use crate::export::looks::ink::pen::turn::{away, Turn};

// How far the eye is from the page, in its units.
pub const EYE: f32 = 1150.0;
const NEAREST: f32 = 0.06;

// Turns, sizes and moves in space: x to the right, y down, z towards us.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solid(pub [[f32; 4]; 3]);

pub const STAYS: Solid = Solid([
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
]);

impl Solid {
    pub fn after(&self, n: &Solid) -> Solid {
        let (a, b) = (&self.0, &n.0);
        Solid(std::array::from_fn(|r| {
            std::array::from_fn(|c| {
                let last = if c == 3 { a[r][3] } else { 0.0 };
                a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c] + last
            })
        }))
    }

    pub fn moved(&self, x: f32, y: f32, z: f32) -> Solid {
        self.after(&Solid([
            [1.0, 0.0, 0.0, x],
            [0.0, 1.0, 0.0, y],
            [0.0, 0.0, 1.0, z],
        ]))
    }

    // Like a wheel, clockwise, in degrees.
    pub fn turned(&self, a: f32) -> Solid {
        if a == 0.0 {
            return *self;
        }
        let (s, c) = a.to_radians().sin_cos();
        self.after(&Solid([
            [c, -s, 0.0, 0.0],
            [s, c, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ]))
    }

    // The top goes back.
    pub fn flipped(&self, a: f32) -> Solid {
        if a == 0.0 {
            return *self;
        }
        let (s, c) = a.to_radians().sin_cos();
        self.after(&Solid([
            [1.0, 0.0, 0.0, 0.0],
            [0.0, c, -s, 0.0],
            [0.0, s, c, 0.0],
        ]))
    }

    // The right side goes back.
    pub fn spun(&self, a: f32) -> Solid {
        if a == 0.0 {
            return *self;
        }
        let (s, c) = a.to_radians().sin_cos();
        self.after(&Solid([
            [c, 0.0, s, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [-s, 0.0, c, 0.0],
        ]))
    }

    pub fn sized(&self, x: f32, y: f32, z: f32, slant: f32) -> Solid {
        let lean = -slant.to_radians().tan() * y;
        self.after(&Solid([
            [x, lean, 0.0, 0.0],
            [0.0, y, 0.0, 0.0],
            [0.0, 0.0, z, 0.0],
        ]))
    }

    // How much its front looks at us: 1 when it is flat, 0 from the side.
    pub fn faces(&self) -> f32 {
        let col = |c: usize| self.0.map(|r| r[c]);
        let (a, b) = (col(0), col(1));
        let n = [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ];
        let long = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        (n[2] / long.max(1e-9)).abs()
    }

    pub fn z(&self) -> f32 {
        self.0[2][3]
    }

    // As the eye sees it, with the point it looks at on the page. Nothing when it is behind the eye.
    pub fn seen(&self, [x, y]: [f32; 2], half: [f32; 2]) -> Option<Turn> {
        let m = &self.0;
        let w = 1.0 - m[2][3] / EYE;
        if w < NEAREST {
            return None;
        }
        let far = [0, 1].map(|c| -m[2][c] / EYE / w);
        let col = |c: usize| {
            let at = |r: usize, eye: f32| m[r][c] / w + eye * far[c];
            [at(0, x), at(1, y)]
        };
        let (a, b) = (col(0), col(1));
        let to = [m[0][3] / w + x, m[1][3] / w + y];
        let t = [a[0], a[1], b[0], b[1], to[0], to[1], far[0], far[1]];
        let corner = |i: usize| {
            let side = |j: usize| if i >> j & 1 == 0 { -1.0 } else { 1.0 };
            away(&t, [side(0) * half[0], side(1) * half[1]])
        };
        (0..4).all(|i| corner(i) * w > NEAREST * 0.7).then_some(t)
    }
}

// A letter, a word, a line or the whole text at rest: its middle, how it is turned, half its size.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Frame {
    pub at: [f32; 2],
    pub turn: f32,
    pub half: [f32; 2],
}

// Moves the group that rests in `f`; `em` is the height that distances are measured in. What it holds
// is given in the places of rest; `own` says that it is given from its own middle instead.
pub fn moved(base: &Solid, f: &Frame, a: &At, em: f32, own: bool) -> Solid {
    if *a == REST && !own {
        return *base;
    }
    let a = &a.0;
    let deg = f.turn.to_degrees();
    let [px, py] = [a[PIVOT] * f.half[0], a[PIVOT + 1] * f.half[1]];
    let m = base
        .moved(f.at[0], f.at[1], 0.0)
        .turned(deg)
        .moved(a[X] * em + px, a[Y] * em + py, a[Z] * em)
        .turned(a[TURN])
        .flipped(a[FLIP])
        .spun(a[SPIN])
        .sized(a[SIZE] * a[WIDE], a[SIZE] * a[TALL], a[SIZE], a[SLANT])
        .moved(-px, -py, 0.0);
    if own {
        return m;
    }
    m.turned(-deg).moved(-f.at[0], -f.at[1], 0.0)
}
