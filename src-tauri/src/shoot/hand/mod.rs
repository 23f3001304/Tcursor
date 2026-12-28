mod path;
mod rhythm;

pub use path::{land, path};
pub use rhythm::{letters, scroll};

// A number from 0 to 1 that looks like chance, but is the same every time: a shot always moves the same way.
pub fn chance(seed: &str, nth: u32) -> f32 {
    let mut h = 0xcbf2_9ce4_8422_2325u64 ^ u64::from(nth).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    for b in seed.bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
    h ^= h >> 29;
    h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    ((h >> 40) as f32) / (1u32 << 24) as f32
}

// Between two numbers.
pub fn between(seed: &str, nth: u32, from: f32, to: f32) -> f32 {
    from + (to - from) * chance(seed, nth)
}
