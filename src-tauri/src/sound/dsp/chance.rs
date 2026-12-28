// Numbers that look random and are the same for the same seed on every computer.
#[derive(Clone, Debug)]
pub struct Chance(u64);

impl Chance {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    // A row of its own for each name, so that one more note in one part changes nothing in another.
    pub fn of(name: &str, seed: u64) -> Self {
        let from = 0xcbf2_9ce4_8422_2325 ^ seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        Self(name.bytes().fold(from, |h, b| {
            (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01B3)
        }))
    }

    pub fn bits(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    // 0 to 1, never 1 itself.
    pub fn unit(&mut self) -> f32 {
        (self.bits() >> 40) as f32 / (1u32 << 24) as f32
    }

    // -1 to 1.
    pub fn both(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }

    pub fn within(&mut self, lo: f32, hi: f32) -> f32 {
        lo + self.unit() * (hi - lo)
    }

    pub fn often(&mut self, part: f32) -> bool {
        self.unit() < part
    }

    pub fn below(&mut self, n: usize) -> usize {
        ((self.unit() * n as f32) as usize).min(n.saturating_sub(1))
    }
}

// Noise that falls by 3 dB an octave, as most sounds of the world do.
#[derive(Clone, Debug, Default)]
pub struct Pink([f32; 3]);

impl Pink {
    pub fn next(&mut self, white: f32) -> f32 {
        let b = &mut self.0;
        b[0] = 0.99765 * b[0] + white * 0.099_046;
        b[1] = 0.963 * b[1] + white * 0.296_516_4;
        b[2] = 0.57 * b[2] + white * 1.052_691_3;
        (b[0] + b[1] + b[2] + white * 0.1848) * 0.22
    }
}
