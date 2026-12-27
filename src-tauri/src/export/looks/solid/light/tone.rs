use super::super::place::{by, mix, P3};
use std::f32::consts::LOG2_E;
use std::sync::OnceLock;

// The two below are not the exact ones but near enough, without a jump, and much faster.
pub fn log2(v: f32) -> f32 {
    let bits = v.to_bits();
    let whole = (bits >> 23) as i32 - 127;
    let m = f32::from_bits(bits & 0x7f_ffff | 0x3f80_0000) - 1.0;
    // Hits 0 and 1 at the ends exactly.
    whole as f32 + m * (1.442 + m * (-0.681_5 + m * (0.341 + m * -0.101_5)))
}

pub fn exp2(v: f32) -> f32 {
    let v = v.clamp(-120.0, 120.0);
    let whole = v.floor();
    let m = v - whole;
    let part = 1.0 + m * (0.695_6 + m * (0.226_2 + m * 0.078_2));
    f32::from_bits(((whole as i32 + 127) << 23) as u32) * part
}

// A number from 0 to `most`, whatever comes in.
pub fn within(v: f32, most: f32) -> f32 {
    v.max(0.0).min(most)
}

pub fn linear(v: f32) -> f32 {
    let v = within(v, 1.0);
    match v <= 0.04045 {
        true => v / 12.92,
        false => ((v + 0.055) / 1.055).powf(2.4),
    }
}

const FINE: usize = 4096;

pub fn encoded(v: f32) -> f32 {
    static TABLE: OnceLock<Vec<f32>> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let one = |v: f32| match v <= 0.003_130_8 {
            true => v * 12.92,
            false => 1.055 * v.powf(1.0 / 2.4) - 0.055,
        };
        (0..=FINE + 1)
            .map(|i| one(i as f32 / FINE as f32).min(1.0))
            .collect()
    });
    let at = v.clamp(0.0, 1.0) * FINE as f32;
    let i = at as usize;
    table[i] + (table[i + 1] - table[i]) * (at - i as f32)
}

// Light goes up in a straight line and bends before it would wash a colour out.
pub fn eased(v: f32, knee: f32, top: f32) -> f32 {
    match v <= knee {
        true => v,
        false => knee + (top - knee) * (1.0 - exp2((knee - v) / (top - knee) * LOG2_E)),
    }
}

// From light to what a screen shows. Something very bright keeps its colour and only slowly turns
// white.
pub fn shown(c: P3) -> P3 {
    let m = c[0].max(c[1]).max(c[2]);
    if m <= 0.94 {
        return c.map(encoded);
    }
    let top = eased(m, 0.94, 1.0);
    let k = top / m;
    mix(by(c, k), [top; 3], (1.0 - k) * 0.4).map(encoded)
}
