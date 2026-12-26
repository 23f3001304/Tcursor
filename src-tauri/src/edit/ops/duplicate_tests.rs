use crate::edit::model::EditDoc;
use crate::edit::ops::api::{apply, EditOp};

fn doc() -> EditDoc {
    serde_json::from_str(
        r#"{"version":2,"clip_ms":20000,"trim":{"in_ms":0,"out_ms":20000},
        "zooms":[{"id":"z0","start_ms":1000,"end_ms":3000,"target":"cursor","scale":1.8,
            "easing":"linear","layer":2,"smart_typing":true}],
        "effects":[{"id":"e0","kind":"blur","start_ms":1000,"end_ms":2500,"layer":1,
            "rect":[0.1,0.2,0.3,0.4]}],
        "texts":[{"id":"t0","start_ms":500,"end_ms":1500,"text":"Hi","layer":3}],
        "captions":[{"id":"c0","start_ms":1000,"end_ms":2000,"text":"one two","words":[
            {"start_ms":1000,"end_ms":1400,"text":"one"},
            {"start_ms":1500,"end_ms":2000,"text":"two"}]}],
        "layout":[{"id":"l0","start_ms":0,"end_ms":4000,"layout":"camera"}],
        "speed":[{"id":"s0","start_ms":2000,"end_ms":4000,"factor":2.0}],
        "camera_moves":[{"id":"k0","t_ms":1000,"x":0.2,"y":0.3,"size":0.4}]}"#,
    )
    .unwrap()
}

fn copy(items: &str) -> EditDoc {
    let mut d = doc();
    let op: EditOp =
        serde_json::from_str(&format!(r#"{{"op":"duplicate","items":[{items}]}}"#)).unwrap();
    apply(&mut d, op);
    d
}

#[test]
fn a_zoom_copy_keeps_everything_but_its_id_place_and_row() {
    let d = copy(r#"{"id":"z0","start_ms":5000,"layer":0}"#);
    assert_eq!(d.zooms[0], doc().zooms[0], "the original is untouched");
    let c = &d.zooms[1];
    assert_eq!(
        (c.id.as_str(), c.start_ms, c.end_ms, c.layer),
        ("z1", 5000, 7000, 0)
    );
    assert_eq!(
        (c.scale, c.easing.as_str(), c.smart_typing),
        (1.8, "linear", true)
    );
}

#[test]
fn a_copy_with_no_row_given_stays_on_its_originals_row() {
    let d = copy(
        r#"{"id":"z0","start_ms":5000},{"id":"e0","start_ms":5000},{"id":"t0","start_ms":5000}"#,
    );
    assert_eq!(
        (d.zooms[1].layer, d.effects[1].layer, d.texts[1].layer),
        (2, 1, 3)
    );
}

#[test]
fn effects_and_texts_copy_with_their_settings_onto_the_given_row() {
    let d = copy(r#"{"id":"e0","start_ms":6000,"layer":4},{"id":"t0","start_ms":7000,"layer":5}"#);
    let (e, t) = (&d.effects[1], &d.texts[1]);
    assert_eq!(
        (e.id.as_str(), e.start_ms, e.end_ms, e.layer),
        ("e1", 6000, 7500, 4)
    );
    assert_eq!(e.rect, Some([0.1, 0.2, 0.3, 0.4]));
    assert_eq!(
        (t.id.as_str(), t.start_ms, t.end_ms, t.layer),
        ("t1", 7000, 8000, 5)
    );
    assert_eq!(t.text, "Hi");
}

#[test]
fn a_caption_copy_takes_its_word_timings_along_and_lands_in_time_order() {
    let d = copy(r#"{"id":"c0","start_ms":0}"#);
    let ids: Vec<&str> = d.captions.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, vec!["cap1", "c0"]);
    let words: Vec<(u32, u32)> = d.captions[0]
        .words
        .iter()
        .map(|w| (w.start_ms, w.end_ms))
        .collect();
    assert_eq!(words, vec![(0, 400), (500, 1000)]);
}

#[test]
fn a_caption_cut_short_by_the_clip_end_drops_the_words_that_no_longer_fit() {
    let d = copy(r#"{"id":"c0","start_ms":19600}"#);
    let c = &d.captions[1];
    assert_eq!((c.start_ms, c.end_ms), (19_600, 20_000));
    assert_eq!(c.words.len(), 1);
    assert_eq!((c.words[0].start_ms, c.words[0].end_ms), (19_600, 20_000));
}

#[test]
fn layouts_speeds_and_camera_moves_copy_too() {
    let d = copy(
        r#"{"id":"l0","start_ms":8000},{"id":"s0","start_ms":9000},{"id":"k0","start_ms":500}"#,
    );
    let (l, s) = (&d.layout[1], &d.speed[1]);
    assert_eq!(
        (l.id.as_str(), l.start_ms, l.end_ms, l.layout.as_str()),
        ("l1", 8000, 12_000, "camera")
    );
    assert_eq!(
        (s.id.as_str(), s.start_ms, s.end_ms, s.factor),
        ("s1", 9000, 11_000, 2.0)
    );
    let moves: Vec<(&str, u32, f32)> = d
        .camera_moves
        .iter()
        .map(|m| (m.id.as_str(), m.t_ms, m.size))
        .collect();
    assert_eq!(moves, vec![("k1", 500, 0.4), ("k0", 1000, 0.4)]);
}

#[test]
fn a_copy_is_clamped_to_the_clip_and_dropped_when_nothing_of_it_is_left() {
    let d = copy(r#"{"id":"z0","start_ms":19000},{"id":"z0","start_ms":20000}"#);
    assert_eq!(d.zooms.len(), 2);
    assert_eq!((d.zooms[1].start_ms, d.zooms[1].end_ms), (19_000, 20_000));
}

#[test]
fn unknown_ids_are_skipped_even_when_an_earlier_copy_just_took_that_id() {
    let d = copy(
        r#"{"id":"nope","start_ms":0},{"id":"z0","start_ms":5000},{"id":"z1","start_ms":9000}"#,
    );
    assert_eq!(d.zooms.len(), 2);
}

#[test]
fn the_same_item_can_be_copied_twice_in_one_go() {
    let d = copy(r#"{"id":"z0","start_ms":5000},{"id":"z0","start_ms":9000}"#);
    let got: Vec<(&str, u32)> = d
        .zooms
        .iter()
        .map(|z| (z.id.as_str(), z.start_ms))
        .collect();
    assert_eq!(got, vec![("z0", 1000), ("z1", 5000), ("z2", 9000)]);
}
