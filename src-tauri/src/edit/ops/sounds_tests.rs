use super::*;
use crate::edit::ops::api::apply;
use serde_json::json;

fn doc() -> EditDoc {
    EditDoc {
        clip_ms: 20_000,
        ..EditDoc::default()
    }
}

fn run(doc: &mut EditDoc, op: Value) {
    apply(doc, serde_json::from_value(op).unwrap());
}

fn add_music(d: &mut EditDoc, music: Value) {
    run(
        d,
        json!({"op":"add_sound","kind":"music","start_ms":0,"end_ms":9000,"music":music}),
    );
}

fn music(d: &EditDoc) -> &Music {
    d.sounds[0].music.as_deref().unwrap()
}

#[test]
fn a_sound_is_added_changed_and_taken_away() {
    let mut d = doc();
    run(
        &mut d,
        json!({"op":"add_sound","kind":"whoosh","start_ms":1000,"end_ms":1700,"gain":0.5}),
    );
    run(
        &mut d,
        json!({"op":"update_sound","id":"snd0","pitch":-3,"strength":2.0,"muted":true}),
    );
    let s = &d.sounds[0];
    assert_eq!(
        (s.gain, s.pitch, s.strength, s.muted),
        (0.5, -3.0, 1.0, true)
    );
    run(&mut d, json!({"op":"remove_sound","id":"snd0"}));
    assert!(d.sounds.is_empty());
}

#[test]
fn unknown_sounds_and_styles_are_not_added() {
    let mut d = doc();
    run(
        &mut d,
        json!({"op":"add_sound","kind":"trombone","start_ms":0,"end_ms":900}),
    );
    add_music(&mut d, json!({"style":"polka"}));
    run(
        &mut d,
        json!({"op":"add_sound","kind":"music","start_ms":0,"end_ms":900}),
    );
    assert!(d.sounds.is_empty());
}

#[test]
fn effects_that_overlap_lie_in_rows_and_music_does_not_count() {
    let mut d = doc();
    add_music(&mut d, json!({"style":"warm"}));
    for at in [1000, 1200, 3000] {
        run(
            &mut d,
            json!({"op":"add_sound","kind":"ping","start_ms":at,"end_ms":at + 900}),
        );
    }
    let rows: Vec<u32> = d.sounds.iter().map(|s| s.layer).collect();
    assert_eq!(rows, [0, 0, 1, 0]);
}

#[test]
fn a_change_of_music_is_laid_over_what_is_there() {
    let mut d = doc();
    add_music(
        &mut d,
        json!({"style":"warm","bpm":112,"key":"D","hits":[5000, 2000, 2000]}),
    );
    assert_eq!(music(&d).hits, [2000, 5000]);
    run(
        &mut d,
        json!({"op":"update_sound","id":"snd0","music":{"bpm":null,"energy":[0.2, 3.0]}}),
    );
    let m = music(&d);
    assert_eq!(
        (m.bpm, m.key.as_deref(), m.energy.as_slice()),
        (None, Some("D"), &[0.2, 1.0][..])
    );
    run(
        &mut d,
        json!({"op":"update_sound","id":"snd0","music":{"style":"polka","key":"A"}}),
    );
    assert_eq!(
        (music(&d).style.as_str(), music(&d).key.as_deref()),
        ("warm", Some("D"))
    );
}

#[test]
fn music_does_not_turn_into_an_effect() {
    let mut d = doc();
    add_music(&mut d, json!({"style":"warm"}));
    run(
        &mut d,
        json!({"op":"update_sound","id":"snd0","kind":"whoosh"}),
    );
    assert!(d.sounds[0].is_music());
    run(
        &mut d,
        json!({"op":"add_sound","kind":"whoosh","start_ms":0,"end_ms":700}),
    );
    run(
        &mut d,
        json!({"op":"update_sound","id":"snd1","kind":"whip"}),
    );
    assert_eq!(d.sounds[1].kind, "whip");
    run(
        &mut d,
        json!({"op":"update_sound","id":"snd1","kind":"music"}),
    );
    assert_eq!(d.sounds[1].kind, "whip");
}

#[test]
fn a_copy_has_a_name_of_its_own() {
    let mut d = doc();
    run(
        &mut d,
        json!({"op":"add_sound","kind":"ping","start_ms":1000,"end_ms":2000,"pitch":4}),
    );
    run(
        &mut d,
        json!({"op":"duplicate","items":[{"id":"snd0","start_ms":5000,"layer":1}]}),
    );
    let s = &d.sounds[1];
    assert_eq!(
        (s.id.as_str(), s.start_ms, s.end_ms, s.layer, s.pitch),
        ("snd1", 5000, 6000, 1, 4.0)
    );
}

#[test]
fn an_effect_is_never_longer_or_shorter_than_it_can_be_and_the_other_end_stays() {
    let mut d = doc();
    run(
        &mut d,
        json!({"op":"add_sound","kind":"whoosh","start_ms":5000,"end_ms":15000}),
    );
    let span = |d: &EditDoc| (d.sounds[0].start_ms, d.sounds[0].end_ms);
    assert_eq!(span(&d), (5000, 7000));
    run(
        &mut d,
        json!({"op":"update_sound","id":"snd0","start_ms":1000,"end_ms":7000}),
    );
    assert_eq!(span(&d), (5000, 7000));
    run(
        &mut d,
        json!({"op":"update_sound","id":"snd0","start_ms":6950,"end_ms":7000}),
    );
    assert_eq!(span(&d), (6750, 7000));
}
