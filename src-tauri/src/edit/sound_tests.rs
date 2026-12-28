use super::*;
use crate::edit::model::EditDoc;

#[test]
fn a_project_without_sounds_is_written_as_before() {
    let text = serde_json::to_string(&EditDoc::default()).unwrap();
    assert!(!text.contains("sounds"));
    let old: EditDoc = serde_json::from_str(r#"{"version":2}"#).unwrap();
    assert!(old.sounds.is_empty());
}

#[test]
fn a_plain_sound_writes_only_what_was_said() {
    let s = SoundItem::new("snd0".into(), "whoosh".into(), 100, 800);
    let v = serde_json::to_value(&s).unwrap();
    let mut keys: Vec<&String> = v.as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(keys, ["end_ms", "id", "kind", "layer", "start_ms"]);
    assert_eq!(serde_json::from_value::<SoundItem>(v).unwrap(), s);
}

#[test]
fn music_keeps_its_parts_and_hits() {
    let text = r#"{"id":"snd1","start_ms":0,"end_ms":9000,"kind":"music","whole":true,"gain":0.8,
        "music":{"style":"warm","parts":[{"at_ms":0,"part":"intro"},{"at_ms":4000,"part":"main"}],"hits":[4000]}}"#;
    let s: SoundItem = serde_json::from_str(text).unwrap();
    let m = s.music.as_deref().unwrap();
    assert_eq!(
        (m.parts[1].part, m.hits.as_slice()),
        (Part::Main, &[4000][..])
    );
    let again: SoundItem = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(again, s);
}
