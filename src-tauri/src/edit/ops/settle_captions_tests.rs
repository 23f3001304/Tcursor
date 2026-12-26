use crate::edit::model::EditDoc;
use crate::edit::ops::api::{apply, EditOp};

fn doc(spans: &[(u32, u32)]) -> EditDoc {
    let captions: Vec<String> = spans
        .iter()
        .enumerate()
        .map(|(i, (s, e))| {
            format!(r#"{{"id":"cap{i}","start_ms":{s},"end_ms":{e},"text":"line {i}"}}"#)
        })
        .collect();
    serde_json::from_str(&format!(
        r#"{{"version":2,"clip_ms":20000,"trim":{{"in_ms":0,"out_ms":0}},"zooms":[],"layout":[],
            "captions":[{}]}}"#,
        captions.join(",")
    ))
    .unwrap()
}

fn run(d: &mut EditDoc, op: &str) {
    apply(d, serde_json::from_str::<EditOp>(op).unwrap());
}

fn put(d: &mut EditDoc, id: u32, start_ms: u32, end_ms: u32) {
    run(
        d,
        &format!(
            r#"{{"op":"update_caption","id":"cap{id}","start_ms":{start_ms},"end_ms":{end_ms}}}"#
        ),
    );
}

fn spans(d: &EditDoc) -> Vec<(&str, u32, u32)> {
    d.captions
        .iter()
        .map(|c| (c.id.as_str(), c.start_ms, c.end_ms))
        .collect()
}

#[test]
fn a_caption_moved_onto_its_neighbours_makes_them_stop_at_its_edges() {
    let mut d = doc(&[(1000, 3000), (3000, 5000), (8000, 9000)]);
    put(&mut d, 2, 2500, 3500);
    assert_eq!(
        spans(&d),
        vec![
            ("cap0", 1000, 2500),
            ("cap2", 2500, 3500),
            ("cap1", 3500, 5000)
        ]
    );
}

#[test]
fn a_caption_stretched_over_the_next_one_leaves_it_at_least_a_readable_moment() {
    let mut d = doc(&[(1000, 3000), (3000, 5000)]);
    put(&mut d, 0, 1000, 9000);
    assert_eq!(
        spans(&d),
        vec![("cap0", 1000, 4800), ("cap1", 4800, 5000)],
        "the neighbour never disappears"
    );
    put(&mut d, 1, 0, 5000);
    assert_eq!(spans(&d), vec![("cap1", 0, 4600), ("cap0", 4600, 4800)]);
}

#[test]
fn a_caption_dropped_in_the_middle_of_a_long_one_shortens_it() {
    let mut d = doc(&[(1000, 9000), (10_000, 11_000)]);
    put(&mut d, 1, 4000, 5000);
    assert_eq!(spans(&d), vec![("cap0", 1000, 4000), ("cap1", 4000, 5000)]);
}

#[test]
fn a_caption_with_no_room_between_two_short_ones_stays_where_it_was() {
    let mut d = doc(&[(1000, 1250), (1250, 1500), (8000, 9000)]);
    put(&mut d, 2, 1100, 2100);
    assert_eq!(
        spans(&d),
        vec![
            ("cap0", 1000, 1250),
            ("cap1", 1250, 1500),
            ("cap2", 8000, 9000)
        ]
    );
}

#[test]
fn captions_moved_together_keep_their_lengths_and_push_nothing_in_the_group() {
    let mut d = doc(&[(1000, 2000), (2000, 3000), (3000, 6000)]);
    run(
        &mut d,
        r#"{"op":"batch","ops":[
            {"op":"update_caption","id":"cap0","start_ms":2500,"end_ms":3500},
            {"op":"update_caption","id":"cap1","start_ms":3500,"end_ms":4500}]}"#,
    );
    assert_eq!(
        spans(&d),
        vec![
            ("cap0", 2500, 3500),
            ("cap1", 3500, 4500),
            ("cap2", 4500, 6000)
        ]
    );
}

#[test]
fn a_copied_caption_wins_over_the_one_it_lands_on() {
    let mut d = doc(&[(1000, 2000), (2000, 6000)]);
    run(
        &mut d,
        r#"{"op":"duplicate","items":[{"id":"cap0","start_ms":3000}]}"#,
    );
    assert_eq!(
        spans(&d),
        vec![
            ("cap0", 1000, 2000),
            ("cap1", 2000, 3000),
            ("cap2", 3000, 4000)
        ]
    );
}

#[test]
fn captions_set_in_one_go_never_overlap() {
    let mut d = doc(&[]);
    run(
        &mut d,
        r#"{"op":"set_captions","captions":[
            {"id":"cap0","start_ms":0,"end_ms":1500,"text":"a"},
            {"id":"cap1","start_ms":1200,"end_ms":2000,"text":"b"},
            {"id":"cap2","start_ms":1200,"end_ms":3000,"text":"c"},
            {"id":"cap3","start_ms":3000,"end_ms":4000,"text":"d"}]}"#,
    );
    assert_eq!(
        spans(&d),
        vec![
            ("cap0", 0, 1200),
            ("cap1", 1200, 2000),
            ("cap2", 2000, 3000),
            ("cap3", 3000, 4000)
        ]
    );
}

#[test]
fn a_caption_that_only_changes_its_words_moves_nothing() {
    let mut d = doc(&[(1000, 3000), (3000, 5000)]);
    let was = spans(&d).iter().map(|s| (s.1, s.2)).collect::<Vec<_>>();
    run(
        &mut d,
        r#"{"op":"update_caption","id":"cap0","text":"other words"}"#,
    );
    let now: Vec<(u32, u32)> = spans(&d).iter().map(|s| (s.1, s.2)).collect();
    assert_eq!(now, was);
    assert_eq!(d.captions[0].text, "other words");
}

fn spoken() -> EditDoc {
    let mut d = doc(&[(5000, 7000)]);
    d.captions[0].words = serde_json::from_str(
        r#"[{"start_ms":5000,"end_ms":5800,"text":"line"},{"start_ms":6000,"end_ms":7000,"text":"0"}]"#,
    )
    .unwrap();
    d
}

fn words(d: &EditDoc) -> Vec<(u32, u32)> {
    d.captions[0]
        .words
        .iter()
        .map(|w| (w.start_ms, w.end_ms))
        .collect()
}

#[test]
fn a_moved_caption_takes_its_word_timings_along_and_a_stretched_one_does_not() {
    let mut d = spoken();
    put(&mut d, 0, 1000, 3000);
    assert_eq!(words(&d), vec![(1000, 1800), (2000, 3000)]);
    put(&mut d, 0, 500, 3000);
    assert_eq!(
        words(&d),
        vec![(1000, 1800), (2000, 3000)],
        "dragging one edge does not move the voice"
    );
}
