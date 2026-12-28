use super::super::tests::{no, put};
use crate::ai::director::draft::blocks::{blocks, line};
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::fixture::workspace;
use serde_json::{json, Value};

fn fx(more: Value) -> Value {
    let mut v = json!({"do": "sound", "kind": "whoosh"});
    for (k, x) in more.as_object().unwrap() {
        v[k] = x.clone();
    }
    v
}

fn music(more: Value) -> Value {
    let mut v = json!({"do": "sound", "kind": "music", "music": {"style": "warm"}});
    for (k, x) in more.as_object().unwrap() {
        v[k] = x.clone();
    }
    v
}

fn lines(w: &Workspace) -> Vec<String> {
    blocks(&w.draft).iter().map(line).collect()
}

fn strongest(w: &Workspace, i: usize) -> f32 {
    let s = &w.draft.sounds[i];
    let hit = crate::sound::catalog::effect(&s.kind).unwrap().hit;
    s.start_ms as f32 + (s.end_ms - s.start_ms) as f32 * hit
}

#[test]
fn an_effect_is_strongest_on_the_moment_it_was_asked_for() {
    let (mut w, _) = workspace();
    put(&mut w, fx(json!({"at": 5, "gain": 0.7}))).unwrap();
    put(
        &mut w,
        fx(json!({"kind": "riser", "at": 12, "secs": 4, "pitch": -2})),
    )
    .unwrap();
    assert!((strongest(&w, 0) - 5_000.0).abs() < 2.0);
    assert!((strongest(&w, 1) - 12_000.0).abs() < 2.0);
    let riser = &w.draft.sounds[1];
    assert_eq!(riser.end_ms - riser.start_ms, 4_000);
    let all = lines(&w).join("\n");
    assert!(all.contains("sound snd0 Whoosh: "), "{all}");
    assert!(
        all.contains("\"whoosh\", strongest at 5, gain 0.7"),
        "{all}"
    );
    assert!(
        all.contains("\"riser\", strongest at 12, pitch -2"),
        "{all}"
    );
}

#[test]
fn an_effect_at_the_very_start_gets_shorter_and_not_late() {
    let (mut w, _) = workspace();
    put(&mut w, fx(json!({"at": 0.2}))).unwrap();
    assert_eq!(w.draft.sounds[0].start_ms, 0);
    assert!((strongest(&w, 0) - 200.0).abs() < 3.0);
}

#[test]
fn a_changed_effect_keeps_what_was_not_said() {
    let (mut w, _) = workspace();
    put(&mut w, fx(json!({"at": 5, "secs": 1}))).unwrap();
    put(
        &mut w,
        json!({"do": "change", "id": "snd0", "at": 8, "take": 3}),
    )
    .unwrap();
    let s = &w.draft.sounds[0];
    assert_eq!((s.end_ms - s.start_ms, s.take), (1_000, 3));
    assert!((strongest(&w, 0) - 8_000.0).abs() < 2.0);
    put(
        &mut w,
        json!({"do": "change", "id": "snd0", "kind": "whip", "secs": 0.4}),
    )
    .unwrap();
    let s = &w.draft.sounds[0];
    assert_eq!((s.kind.as_str(), s.end_ms - s.start_ms), ("whip", 400));
    put(&mut w, json!({"do": "remove", "ids": ["snd0"]})).unwrap();
    assert!(w.draft.sounds.is_empty());
}

#[test]
fn what_cannot_be_made_comes_back_with_its_reason() {
    let (mut w, _) = workspace();
    no(
        &mut w,
        fx(json!({"kind": "wosh", "at": 2})),
        "There is no sound \"wosh\"",
    );
    no(
        &mut w,
        fx(json!({"kind": "whoosh-lang", "at": 2})),
        "Did you mean whoosh-long",
    );
    no(&mut w, fx(json!({})), "it needs \"at\"");
    no(
        &mut w,
        fx(json!({"at": 2, "secs": 9})),
        "lasts from 0.25 to 2 s",
    );
    no(
        &mut w,
        fx(json!({"at": 2, "whole": true})),
        "\"whole\" is not for an effect",
    );
    no(&mut w, music(json!({"at": 2})), "\"at\" is not for music");
    no(&mut w, music(json!({"music": {}})), "music needs");
    let with = |m: Value| music(json!({"music": m}));
    no(
        &mut w,
        with(json!({"style": "techno"})),
        "the styles of music are warm",
    );
    let more = |k: &str, v: Value| {
        let mut m = json!({"style": "warm"});
        m[k] = v;
        with(m)
    };
    no(&mut w, more("bpm", json!(300)), "from 50 to 200");
    no(&mut w, more("key", json!("H moll")), "such as \"D minor\"");
    no(&mut w, more("hits", json!([99])), "before the end at 30");
    no(
        &mut w,
        more("parts", json!([[3, "chorus"]])),
        "one of intro, build",
    );
    no(&mut w, more("energy", json!([2])), "from 0 to 1");
    no(&mut w, more("loud", json!(1)), "music has no \"loud\"");
}

#[test]
fn music_goes_with_the_whole_film_and_there_is_one_at_a_time() {
    let (mut w, _) = workspace();
    let own = json!({"style": "house", "hits": [12.4], "parts": [[0, "intro"], [12.4, "main"]]});
    put(&mut w, music(json!({"music": own}))).unwrap();
    let s = &w.draft.sounds[0];
    assert!(s.whole);
    assert_eq!(s.music.as_ref().unwrap().hits, [12_400]);
    let said = lines(&w).join("\n");
    assert!(
        said.contains("sound snd0 Soft house: whole video, music {"),
        "{said}"
    );
    assert!(said.contains("\"hits\":[12.4]"), "{said}");
    assert!(said.contains("[12.4,\"main\"]"), "{said}");
    no(
        &mut w,
        music(json!({"from": 2, "to": 9})),
        "There is music already: snd0",
    );
    put(
        &mut w,
        json!({"do": "change", "id": "snd0", "music": {"style": "lofi", "hits": null}}),
    )
    .unwrap();
    let m = w.draft.sounds[0].music.clone().unwrap();
    assert_eq!(
        (m.style.as_str(), m.hits.len(), m.parts.len()),
        ("lofi", 0, 2)
    );
    put(
        &mut w,
        json!({"do": "change", "id": "snd0", "from": 0, "to": 9}),
    )
    .unwrap();
    let s = &w.draft.sounds[0];
    assert_eq!((s.whole, s.end_ms), (false, 9_000));
    put(&mut w, music(json!({"from": 9, "to": 20}))).unwrap();
    no(
        &mut w,
        json!({"do": "change", "id": "snd1", "from": 4, "to": 20}),
        "There is music already",
    );
}

#[test]
fn sounds_and_music_are_cleared_apart() {
    let (mut w, _) = workspace();
    put(&mut w, fx(json!({"at": 5}))).unwrap();
    put(&mut w, music(json!({}))).unwrap();
    put(&mut w, json!({"do": "clear", "what": "sounds"})).unwrap();
    assert!(w.draft.sounds.iter().all(|s| s.is_music()));
    put(&mut w, json!({"do": "clear", "what": "music"})).unwrap();
    assert!(w.draft.sounds.is_empty());
}
