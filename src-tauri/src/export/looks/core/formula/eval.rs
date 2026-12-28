use super::fun::{Fun, MOST};
use super::more::more;
use super::table::{told, Table};
use super::{Formula, Node};
use crate::edit::words::motion::Ease;
use crate::export::looks::ink::free::act::ease::ease;
use std::f32::consts::TAU;

// How large a number can get, as a shader has it, and in a drawing, where nothing else has to agree with it.
const FAR: f32 = 1e6;
const FARTHER: f32 = 1e12;

// INVARIANT: these two are the same as `f_rand` and `f_noise` in `wgsl.rs`, so a formula means the same
// for a letter and for a pixel.
pub(super) fn rand(x: f32, y: f32) -> f32 {
    let mut v = [x, y].map(|v| ((v * 256.0 + 0.5).floor() as i32 as u32).wrapping_mul(1664525));
    v = v.map(|v| v.wrapping_add(1013904223));
    for _ in 0..2 {
        v[0] = v[0].wrapping_add(v[1].wrapping_mul(1664525));
        v[1] = v[1].wrapping_add(v[0].wrapping_mul(1664525));
        v = v.map(|v| v ^ (v >> 16));
    }
    (v[0] >> 8) as f32 / 16777216.0
}

// Smooth chance from 0 to 1 that has no squares in it: every corner of the grid has a slope of its own.
fn noise(x: f32, y: f32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let (fx, fy) = (x - i, y - j);
    let [a, b] = [fx, fy].map(|f| f * f * f * (f * (f * 6.0 - 15.0) + 10.0));
    let corner = |dx: f32, dy: f32| {
        let way = rand(i + dx, j + dy) * TAU;
        way.cos() * (fx - dx) + way.sin() * (fy - dy)
    };
    let row = |dy: f32| {
        let (l, r) = (corner(0.0, dy), corner(1.0, dy));
        l + (r - l) * a
    };
    let (top, low) = (row(0.0), row(1.0));
    (0.5 + 0.72 * (top + (low - top) * b)).clamp(0.0, 1.0)
}

// Each step is turned a little, so that the grids of the steps never lie on each other.
fn fbm(mut x: f32, mut y: f32) -> f32 {
    let (mut v, mut a) = (0.0, 0.5333);
    for _ in 0..4 {
        v += a * noise(x, y);
        (x, y) = (x * 1.624 - y * 1.218 + 7.1, x * 1.218 + y * 1.624 + 3.7);
        a *= 0.5;
    }
    v
}

fn soft(a: f32, b: f32, x: f32) -> f32 {
    let d = b - a;
    let d = if d.abs() < 1e-6 { 1e-6 } else { d };
    let t = ((x - a) / d).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn part(v: f32, most: f32) -> f32 {
    let by = if most.abs() < 1e-6 { 1e-6 } else { most };
    v - by * (v / by).floor()
}

// What a formula is worked out from.
#[derive(Clone, Copy)]
pub struct From<'a> {
    pub names: &'a [f32],
    pub table: Table<'a>,
    far: f32,
}

impl<'a> From<'a> {
    pub fn names(names: &'a [f32]) -> From<'a> {
        From {
            names,
            table: Table::default(),
            far: FAR,
        }
    }
}

fn work(f: Fun, v: [f32; MOST], many: usize, table: &Table) -> f32 {
    let [a, b, c, ..] = v;
    let yes = |v: bool| v as u8 as f32;
    match f {
        Fun::Add => a + b,
        Fun::Sub => a - b,
        Fun::Mul => a * b,
        Fun::Div => a / if b.abs() < 1e-6 { 1e-6 } else { b },
        Fun::Neg => -a,
        Fun::Less => yes(a < b),
        Fun::More => yes(a > b),
        Fun::If => {
            if a > 0.5 {
                b
            } else {
                c
            }
        }
        Fun::Sin => a.sin(),
        Fun::Cos => a.cos(),
        Fun::Tan => a.tan(),
        Fun::Atan => a.atan2(if many < 2 { 1.0 } else { b }),
        Fun::Abs => a.abs(),
        Fun::Sign => yes(a > 0.0) - yes(a < 0.0),
        Fun::Floor => a.floor(),
        Fun::Ceil => a.ceil(),
        Fun::Round => (a + 0.5).floor(),
        Fun::Fract => a - a.floor(),
        Fun::Sqrt => a.max(0.0).sqrt(),
        Fun::Exp => a.min(14.0).exp(),
        Fun::Log => a.max(1e-6).ln(),
        Fun::Pow => a.abs().max(1e-6).powf(b).min(FARTHER),
        Fun::Mod => part(a, b),
        Fun::Min => a.min(b),
        Fun::Max => a.max(b),
        Fun::Clamp if many < 3 => a.max(0.0).min(1.0),
        Fun::Clamp => a.max(b).min(c),
        Fun::Mix => a + (b - a) * c,
        Fun::Step => yes(b >= a),
        Fun::Smoothstep => soft(a, b, c),
        Fun::Length => (a * a + b * b).sqrt(),
        Fun::Rand => rand(a, b),
        Fun::Noise => noise(a, b),
        Fun::Fbm => fbm(a, b),
        Fun::Ease => ease(Ease::Smooth, a),
        Fun::Spring => ease(Ease::Spring, a),
        Fun::Bounce => ease(Ease::Bounce, a),
        Fun::Pulse => 1.0 - soft(0.0, 1.0, (a - b).abs() / c.abs().max(1e-6)),
        _ => more(f, v, many).unwrap_or_else(|| told(f, v, many, table)),
    }
}

impl Node {
    pub fn eval(&self, from: &From) -> f32 {
        let v = match self {
            Node::Num(v) => *v,
            Node::Name(i) => from.names.get(*i).copied().unwrap_or(0.0),
            Node::Call(f, all) => {
                let v = std::array::from_fn(|i| all.get(i).map_or(0.0, |n| n.eval(from)));
                work(*f, v, all.len(), &from.table)
            }
        };
        if v.is_finite() {
            v.clamp(-from.far, from.far)
        } else {
            0.0
        }
    }
}

impl Formula {
    pub fn eval(&self, names: &[f32]) -> f32 {
        self.of(From::names(names))
    }

    // The same for one of a drawing, which may ask for what stands in its table.
    pub fn reading(&self, names: &[f32], table: Table) -> f32 {
        self.of(From {
            names,
            table,
            far: FARTHER,
        })
    }

    fn of(&self, from: From) -> f32 {
        if self.steps.is_empty() {
            return self.top.eval(&from);
        }
        let mut all = Vec::with_capacity(from.names.len() + self.steps.len());
        all.extend_from_slice(from.names);
        for (_, step) in &self.steps {
            let v = step.eval(&From {
                names: &all,
                ..from
            });
            all.push(v);
        }
        self.top.eval(&From {
            names: &all,
            ..from
        })
    }
}
