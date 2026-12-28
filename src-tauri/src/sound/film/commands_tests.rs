use super::*;
use serde_json::json;

fn trial(v: serde_json::Value) -> Option<Stereo> {
    tried(&serde_json::from_value(v).unwrap())
}

#[test]
fn an_effect_is_tried_at_its_own_length_or_the_one_asked_for() {
    let own = trial(json!({"kind":"whoosh"})).unwrap();
    assert_eq!(own.len(), (0.7 * RATE as f32) as usize);
    let long = trial(json!({"kind":"whoosh","secs":1.5})).unwrap();
    assert_eq!(long.len(), (1.5 * RATE as f32) as usize);
}

#[test]
fn a_style_is_tried_with_a_short_piece() {
    let x = trial(json!({"kind":"music","style":"lofi"})).unwrap();
    assert_eq!(x.len(), (TRIED_SECS * RATE as f32) as usize);
    assert!(trial(json!({"kind":"music","style":"polka"})).is_none());
    assert!(trial(json!({"kind":"trombone"})).is_none());
}

#[test]
fn a_wave_is_highest_where_the_sound_is() {
    let x = trial(json!({"kind":"riser","secs":4.0})).unwrap();
    let w = wave(&x);
    let top = w.iter().position(|v| *v == 255).unwrap();
    assert!((top as f32 / w.len() as f32 - 0.86).abs() < 0.1);
    assert!(w[2] < 60);
}
