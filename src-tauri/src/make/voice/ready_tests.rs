use super::*;
use crate::ports::voice::fake::{hum, wav};

#[test]
fn any_file_becomes_one_clean_channel() {
    let (x, _) = hum("One two three", 16_000, 1.0);
    let long = x.len() as f32 / 16_000.0;
    let read_at = |pace: f32| read(&wav(&x, 16_000), pace).unwrap().len() as f32 / RATE as f32;
    assert!((read_at(1.0) - long).abs() < 0.02);
    assert!((read_at(1.25) - long / 1.25).abs() < 0.06);
    assert!(read(b"no sound", 1.0).is_err());
}

#[test]
fn the_silence_around_it_goes_away() {
    let (x, marks) = hum("One two", RATE, 1.0);
    let (out, cut) = trimmed(&x);
    assert!((60..=100).contains(&cut), "{cut}");
    assert!(ms(marks[0].1) - cut <= LEAD + 10);
    assert!(x.len() - out.len() > samples(350));
    assert_eq!((out[0], out[out.len() - 1]), (0.0, 0.0));
}

#[test]
fn a_whisper_and_a_shout_end_equally_loud() {
    let (x, _) = hum(
        "Every click you make is a decision and that is that",
        RATE,
        1.0,
    );
    for by in [0.05, 4.0] {
        let own = levelled(x.iter().map(|v| v * by).collect());
        let both = Stereo {
            l: own.clone(),
            r: own,
        };
        assert!((loudness(&both) - LOUD).abs() < 0.7, "{}", loudness(&both));
        assert!(both.peak() <= 0.85);
    }
}
