use super::super::place::P3;

// What can be seen of a surface from close by. It lies in the body and goes with it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Grain {
    #[default]
    None,
    // Fibres that catch a little light.
    Paper,
    // Clouds, thin layers and small dark and bright grains.
    Stone,
    // Fine lines from the left to the right.
    Brushed,
}

fn chance(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343)
        ^ (y as u32).wrapping_mul(0xd816_3841)
        ^ (z as u32).wrapping_mul(0xcb1a_b31f);
    h = (h ^ (h >> 13)).wrapping_mul(0x5bd1_e995);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32 * 2.0 - 1.0
}

// Goes evenly from chance to chance, from -1 to 1, one of them for each whole number.
fn noise(p: P3) -> f32 {
    let from = p.map(|v| v.floor());
    let [x, y, z] = from.map(|v| v as i32);
    let t = [0, 1, 2].map(|i| {
        let v = p[i] - from[i];
        v * v * (3.0 - 2.0 * v)
    });
    let line = |y: i32, z: i32| {
        let (a, b) = (chance(x, y, z), chance(x.wrapping_add(1), y, z));
        a + (b - a) * t[0]
    };
    let (y1, z1) = (y.wrapping_add(1), z.wrapping_add(1));
    let (a, b) = (line(y, z), line(y1, z));
    let (c, d) = (line(y, z1), line(y1, z1));
    let (a, c) = (a + (b - a) * t[1], c + (d - c) * t[1]);
    a + (c - a) * t[2]
}

impl Grain {
    // How much brighter or darker the surface is at a point of the body, in short sides of the picture. `fine` is how
    // many pixels one of those has: what is too small for them is left out, so that nothing flickers.
    pub fn at(self, p: P3, fine: f32) -> f32 {
        let on = |p: P3, [x, y, z]: P3, much: f32| {
            let most = x.max(y).max(z);
            let much = much * ((fine / most - 1.0) / 1.2).clamp(0.0, 1.0);
            match much > 0.0 {
                true => noise([p[0] * x, p[1] * y, p[2] * z]) * much,
                false => 0.0,
            }
        };
        let of = |by: P3, much: f32| on(p, by, much);
        // Grains that lay along the sides of a body would look like pixels.
        let [x, y, z] = p;
        let [x, y] = [0.8 * x + 0.6 * y, 0.8 * y - 0.6 * x];
        let slanted = [0.8 * x + 0.6 * z, y, 0.8 * z - 0.6 * x];
        1.0 + match self {
            Grain::None => 0.0,
            Grain::Paper => on(slanted, [420.0; 3], 0.035) + of([60.0, 95.0, 60.0], 0.03),
            Grain::Stone => {
                let spots = on(slanted, [300.0; 3], 1.0);
                of([5.0, 13.0, 5.0], 0.10)
                    + of([24.0, 70.0, 24.0], 0.07)
                    + spots * spots * spots * 0.30
            }
            Grain::Brushed => of([5.0, 620.0, 620.0], 0.13) + of([2.0, 170.0, 170.0], 0.07),
        }
    }
}
