use crate::sound::dsp::filter::{Filter, Shape};
use crate::sound::dsp::stereo::Stereo;

// A tenth of a second. A block of the measure is four of them, and a new one starts with each.
const PART: usize = 4_800;
const OFF: f64 = -0.691;

// How loud the ear hears each tenth of a second, as a mean square of both sides.
fn heard(x: &[f32]) -> Vec<f64> {
    // The standard names 1682 Hz for the start of this shelf. Its middle, which counts here, lies lower.
    let mut head = Filter::new(Shape::HighShelf {
        hz: 1_499.0,
        db: 4.0,
    });
    let mut deep = Filter::new(Shape::High { hz: 38.1, q: 0.5 });
    x.chunks(PART)
        .map(|c| {
            let sum: f32 = c
                .iter()
                .map(|&v| {
                    let y = deep.run(head.run(v));
                    y * y
                })
                .sum();
            sum as f64 / PART as f64
        })
        .collect()
}

fn lufs(mean: f64) -> f64 {
    OFF + 10.0 * mean.max(1e-12).log10()
}

// The loudness of the whole in LUFS, as broadcasters measure it (BS.1770): quiet stretches do not count.
pub fn loudness(x: &Stereo) -> f32 {
    let (l, r) = rayon::join(|| heard(&x.l), || heard(&x.r));
    let parts: Vec<f64> = l.iter().zip(&r).map(|(a, b)| a + b).collect();
    of_parts(&parts)
}

fn of_parts(parts: &[f64]) -> f32 {
    let blocks: Vec<f64> = if parts.len() < 4 {
        vec![parts.iter().sum::<f64>() / parts.len().max(1) as f64]
    } else {
        parts
            .windows(4)
            .map(|w| w.iter().sum::<f64>() / 4.0)
            .collect()
    };
    let mean = |over: f64| {
        let kept: Vec<f64> = blocks.iter().copied().filter(|b| lufs(*b) > over).collect();
        (!kept.is_empty()).then(|| kept.iter().sum::<f64>() / kept.len() as f64)
    };
    let Some(first) = mean(-70.0) else {
        return -70.0;
    };
    lufs(mean(lufs(first) - 10.0).unwrap_or(first)) as f32
}
