use crate::sound::dsp::filter::{Filter, Shape};
use crate::sound::dsp::stereo::Stereo;

// What well mixed music has in each octave, in dB against the one around 1 kHz.
const WANT: [(f32, f32); 8] = [
    (63.0, 5.5),
    (125.0, 4.0),
    (250.0, 2.8),
    (500.0, 1.4),
    (1_000.0, 0.0),
    (2_000.0, -1.2),
    (4_000.0, -2.8),
    (9_000.0, -5.5),
];
// Most that is added to an octave or taken away from it.
const UP: f32 = 7.0;
const DOWN: f32 = -6.0;
// Part of the way to the wish that is gone. The rest is the character of the style.
const WAY: f32 = 0.8;
const BLOCKS: usize = 80;
const BLOCK: usize = 6_000;
const WARM_UP: usize = 1_200;

// The octaves of the loud part of a sound: blocks from all over it, the quiet ones count little by themselves.
fn octaves(x: &Stereo) -> [f32; 8] {
    let last = x.len().saturating_sub(BLOCK);
    WANT.map(|(hz, _)| {
        let mut sum = 0.0;
        for k in 0..BLOCKS {
            let from = last * k / BLOCKS;
            let to = (from + BLOCK).min(x.len());
            let mut f = Filter::band(hz, 1.41);
            for (i, (l, r)) in x.l[from..to].iter().zip(&x.r[from..to]).enumerate() {
                let v = f.run((l + r) * 0.5);
                if i > WARM_UP {
                    sum += v * v;
                }
            }
        }
        10.0 * (sum / (BLOCKS * (BLOCK - WARM_UP)) as f32)
            .max(1e-12)
            .log10()
    })
}

// Brings the balance of low and high near to what the ear is used to. `dark` takes so many decibels more from
// each octave above 1 kHz.
pub fn balance(x: &mut Stereo, dark: f32) {
    let has = octaves(x);
    let wish = |i: usize| WANT[i].1 - dark * (i as f32 - 4.0).max(0.0);
    let off = (2..6).map(|i| wish(i) - has[i]).sum::<f32>() / 4.0;
    let shapes: Vec<Shape> = (0..8)
        .map(|i| {
            let most = if i < 2 { 2.0 } else { UP };
            let by = ((wish(i) - has[i] - off) * WAY).clamp(DOWN, most);
            let hz = WANT[i].0;
            match i {
                0 => Shape::LowShelf { hz: 85.0, db: by },
                7 => Shape::HighShelf {
                    hz: 7_000.0,
                    db: by,
                },
                _ => Shape::Bell { hz, q: 1.1, db: by },
            }
        })
        .collect();
    x.tint(&shapes);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sound::dsp::chance::Chance;

    #[test]
    fn white_noise_comes_out_nearer_to_the_slope_of_music() {
        let mut c = Chance::new(3);
        let l: Vec<f32> = (0..96_000).map(|_| c.both() * 0.3).collect();
        let mut x = Stereo { r: l.clone(), l };
        let before = octaves(&x);
        balance(&mut x, 0.0);
        let after = octaves(&x);
        let fell = (before[7] - before[4]) - (after[7] - after[4]);
        assert!((2.0..9.0).contains(&fell), "{fell}");
    }
}
