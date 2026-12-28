use crate::sound::SR;

// What a filter does to the sound. `q` is 0.7 for a plain slope, higher rings at `hz`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Low { hz: f32, q: f32 },
    High { hz: f32, q: f32 },
    // As loud at `hz` as before, softer around it.
    Band { hz: f32, q: f32 },
    Bell { hz: f32, q: f32, db: f32 },
    LowShelf { hz: f32, db: f32 },
    HighShelf { hz: f32, db: f32 },
}

pub const PLAIN: f32 = 0.707;

pub fn gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

pub fn db(gain: f32) -> f32 {
    20.0 * gain.max(1e-9).log10()
}

// INVARIANT: what fades away becomes nothing. Numbers near the smallest a computer knows take it a hundred
// times as long, and a filter behind silence would be full of them.
#[inline]
pub fn quiet(x: f32) -> f32 {
    if x.abs() < 1e-18 {
        0.0
    } else {
        x
    }
}

// One filter with two states that can be turned while it runs without a click.
#[derive(Clone, Copy, Debug)]
pub struct Filter {
    a: [f32; 3],
    m: [f32; 3],
    s: [f32; 2],
}

impl Filter {
    pub fn new(shape: Shape) -> Self {
        let mut f = Self {
            a: [0.0; 3],
            m: [0.0; 3],
            s: [0.0; 2],
        };
        f.turn(shape);
        f
    }

    pub fn low(hz: f32) -> Self {
        Self::new(Shape::Low { hz, q: PLAIN })
    }

    pub fn high(hz: f32) -> Self {
        Self::new(Shape::High { hz, q: PLAIN })
    }

    pub fn band(hz: f32, q: f32) -> Self {
        Self::new(Shape::Band { hz, q })
    }

    pub fn turn(&mut self, shape: Shape) {
        let g_of = |hz: f32| (std::f32::consts::PI * (hz / SR).clamp(0.0002, 0.49)).tan();
        let (g, k, m) = match shape {
            Shape::Low { hz, q } => (g_of(hz), 1.0 / q, [0.0, 0.0, 1.0]),
            Shape::High { hz, q } => (g_of(hz), 1.0 / q, [1.0, -1.0 / q, -1.0]),
            Shape::Band { hz, q } => (g_of(hz), 1.0 / q, [0.0, 1.0 / q, 0.0]),
            Shape::Bell { hz, q, db } => {
                let a = 10f32.powf(db / 40.0);
                let k = 1.0 / (q * a);
                (g_of(hz), k, [1.0, k * (a * a - 1.0), 0.0])
            }
            Shape::LowShelf { hz, db } => {
                let a = 10f32.powf(db / 40.0);
                let k = 1.0 / PLAIN;
                (g_of(hz) / a.sqrt(), k, [1.0, k * (a - 1.0), a * a - 1.0])
            }
            Shape::HighShelf { hz, db } => {
                let a = 10f32.powf(db / 40.0);
                let k = 1.0 / PLAIN;
                (
                    g_of(hz) * a.sqrt(),
                    k,
                    [a * a, k * (1.0 - a) * a, 1.0 - a * a],
                )
            }
        };
        let a1 = 1.0 / (1.0 + g * (g + k));
        self.a = [a1, g * a1, g * g * a1];
        self.m = m;
    }

    #[inline]
    pub fn run(&mut self, x: f32) -> f32 {
        let v3 = x - self.s[1];
        let v1 = self.a[0] * self.s[0] + self.a[1] * v3;
        let v2 = self.s[1] + self.a[1] * self.s[0] + self.a[2] * v3;
        self.s[0] = quiet(2.0 * v1 - self.s[0]);
        self.s[1] = quiet(2.0 * v2 - self.s[1]);
        self.m[0] * x + self.m[1] * v1 + self.m[2] * v2
    }

    pub fn all(mut self, x: &mut [f32]) {
        for v in x {
            *v = self.run(*v);
        }
    }
}

#[inline]
pub fn through(two: &mut [Filter; 2], x: f32) -> f32 {
    let x = two[0].run(x);
    two[1].run(x)
}
