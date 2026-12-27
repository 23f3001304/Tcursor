use crate::export::looks::core::space::P2;

pub type Rgb = [f32; 3];

pub const fn hex(v: u32) -> Rgb {
    [
        ((v >> 16) & 255) as f32 / 255.0,
        ((v >> 8) & 255) as f32 / 255.0,
        (v & 255) as f32 / 255.0,
    ]
}

pub const INK: Rgb = hex(0x0e1a2f);
pub const PAPER: Rgb = hex(0xfbfaf7);
pub const NIGHT: Rgb = hex(0x060c1c);

pub fn light(c: Rgb) -> f32 {
    0.21 * c[0] + 0.72 * c[1] + 0.07 * c[2]
}

// Dark or light words, whichever can be read on this colour.
pub fn on(c: Rgb) -> Rgb {
    if light(c) > 0.56 {
        INK
    } else {
        PAPER
    }
}

// A colour, or up to four of them along a line. `at` holds where the two in the middle stand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint {
    pub tones: [Rgb; 4],
    pub alphas: [f32; 4],
    pub at: [f32; 2],
    pub from: P2,
    pub to: P2,
}

impl From<Rgb> for Paint {
    fn from(c: Rgb) -> Paint {
        Paint {
            tones: [c; 4],
            alphas: [1.0; 4],
            at: [0.0; 2],
            from: [0.0; 2],
            to: [0.0; 2],
        }
    }
}

impl Paint {
    // Two colours with their opacities, from one point to another.
    pub fn two(a: (Rgb, f32), b: (Rgb, f32), from: P2, to: P2) -> Paint {
        Paint::four([a, b, b, b], [1.0, 1.0], from, to)
    }

    pub fn four(stops: [(Rgb, f32); 4], at: [f32; 2], from: P2, to: P2) -> Paint {
        Paint {
            tones: stops.map(|s| s.0),
            alphas: stops.map(|s| s.1),
            at,
            from,
            to,
        }
    }

    pub fn thin(mut self, alpha: f32) -> Paint {
        self.alphas = self.alphas.map(|a| a * alpha);
        self
    }

    pub fn seen(&self) -> bool {
        self.alphas.iter().any(|a| *a > 0.002)
    }

    // The line of the colours as a sum: how far along it a point lies is x * a + y * b + c.
    pub fn along(&self) -> [f32; 3] {
        let d = [self.to[0] - self.from[0], self.to[1] - self.from[1]];
        let long = d[0] * d[0] + d[1] * d[1];
        if long < 1e-9 {
            return [0.0; 3];
        }
        let (a, b) = (d[0] / long, d[1] / long);
        [a, b, -(self.from[0] * a + self.from[1] * b)]
    }
}

// INVARIANT: whole numbers up to 2^24 survive in an f32, so a colour of three bytes fits into one, and so
// do two opacities of twelve bits. `ink.wgsl` takes them apart again.
pub fn colour_in_one(c: Rgb) -> f32 {
    let b = c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round());
    b[0] * 65536.0 + b[1] * 256.0 + b[2]
}

pub fn two_in_one(a: f32, b: f32) -> f32 {
    let [a, b] = [a, b].map(|v| (v.clamp(0.0, 1.0) * 4095.0).round());
    a * 4096.0 + b
}

#[cfg(test)]
#[path = "paint_tests.rs"]
mod tests;
