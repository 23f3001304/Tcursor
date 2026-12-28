use super::limit::{limit, true_peak};
use super::loud::loudness;
use crate::sound::dsp::chance::Chance;
use crate::sound::dsp::stereo::Stereo;
use crate::sound::SR;

fn tone(hz: f32, loud: f32, secs: f32) -> Stereo {
    let l: Vec<f32> = (0..(secs * SR) as usize)
        .map(|i| (i as f32 * hz / SR * std::f32::consts::TAU).sin() * loud)
        .collect();
    Stereo { r: l.clone(), l }
}

// The measure's own check: a tone of 997 Hz at -20 dB on both sides is -20 LUFS.
#[test]
fn a_test_tone_measures_what_the_standard_says() {
    for db in [-20.0, -33.0] {
        let x = tone(997.0, 10f32.powf(db / 20.0), 5.0);
        assert!((loudness(&x) - db).abs() < 0.1, "{}", loudness(&x));
    }
}

#[test]
fn silence_between_two_tones_does_not_make_them_softer() {
    let mut x = tone(997.0, 0.1, 5.0);
    x.l.resize(20 * SR as usize, 0.0);
    x.r.resize(20 * SR as usize, 0.0);
    assert!((loudness(&x) + 20.0).abs() < 0.4, "{}", loudness(&x));
}

// At a quarter of the rate and 45 degrees every sample lies 3 dB under the top of the wave.
#[test]
fn a_peak_between_two_samples_is_found() {
    let l: Vec<f32> = (0..4_800)
        .map(|i| {
            let edge = (i.min(4_799 - i) as f32 / 500.0).min(1.0);
            ((i as f32 + 0.5) * std::f32::consts::FRAC_PI_2).sin() * 0.5 * edge
        })
        .collect();
    let x = Stereo { r: l.clone(), l };
    assert!(x.peak() < 0.36);
    assert!((true_peak(&x) - 0.5).abs() < 0.02, "{}", true_peak(&x));
}

#[test]
fn the_limiter_holds_the_top_and_leaves_the_rest_alone() {
    let mut c = Chance::new(3);
    let mut x = Stereo::secs(2.0);
    for i in 0..x.len() {
        let loud = if (40_000..41_000).contains(&i) {
            2.0
        } else {
            0.2
        };
        (x.l[i], x.r[i]) = (c.both() * loud, c.both() * loud);
    }
    let was = x.clone();
    limit(&mut x, 0.8);
    assert!(true_peak(&x) <= 0.81, "{}", true_peak(&x));
    assert_eq!(x.l[..39_000], was.l[..39_000]);
    assert!((x.l[90_000] - was.l[90_000]).abs() < 1e-3);
}
