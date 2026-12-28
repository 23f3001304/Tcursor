use super::*;
use crate::edit::ops::api::{apply, EditOp};
use crate::export::remap::TimeMap;
use serde_json::json;

fn doc() -> EditDoc {
    EditDoc {
        clip_ms: 10_000,
        ..EditDoc::default()
    }
}

fn run(d: &mut EditDoc, op: serde_json::Value) {
    apply(d, serde_json::from_value::<EditOp>(op).unwrap());
}

fn ranges(d: &EditDoc) -> Vec<(u32, u32)> {
    d.clips
        .iter()
        .map(|c| (c.src_in_ms, c.src_out_ms))
        .collect()
}

#[test]
fn a_scene_lies_behind_the_recording_on_its_clock_and_where_it_is_wanted_in_the_film() {
    let mut d = doc();
    run(&mut d, json!({"op": "add_scene", "at_ms": 0, "ms": 3000}));
    run(
        &mut d,
        json!({"op": "add_scene", "at_ms": 4000, "ms": 2000}),
    );
    run(&mut d, json!({"op": "add_scene", "ms": 1000}));
    let want = [
        (10_000, 13_000),
        (0, 4000),
        (13_000, 15_000),
        (4000, 10_000),
        (15_000, 16_000),
    ];
    assert_eq!(ranges(&d), want);
    let map = TimeMap::of(&d, 10_000);
    assert_eq!(map.out_dur_ms(), 16_000);
    assert_eq!((map.out_of(10_500), map.out_of(13_500)), (500, 7500));
    let empty: Vec<bool> = map.clip_spans(60).iter().map(|s| s.scene).collect();
    assert_eq!(empty, [true, false, true, false, true]);
}

#[test]
fn blocks_can_stand_on_a_scene() {
    let mut d = doc();
    run(&mut d, json!({"op": "add_scene", "ms": 3000}));
    run(
        &mut d,
        json!({"op": "add_look", "look": "graphic", "start_ms": 10_000, "end_ms": 13_000}),
    );
    let k = &d.looks[0];
    assert_eq!((k.start_ms, k.end_ms), (10_000, 13_000));
}

#[test]
fn a_longer_scene_takes_along_what_fills_it_and_moves_what_is_behind_it() {
    let mut d = doc();
    run(&mut d, json!({"op": "add_scene", "ms": 3000}));
    run(&mut d, json!({"op": "add_scene", "ms": 3000}));
    for (a, b) in [(10_000, 13_000), (10_500, 11_000), (13_000, 16_000)] {
        run(
            &mut d,
            json!({"op": "add_look", "look": "graphic", "start_ms": a, "end_ms": b}),
        );
    }
    let id = d.clips[1].id.clone();
    run(
        &mut d,
        json!({"op": "update_clip", "id": id, "src_out_ms": 15_000}),
    );
    assert_eq!(
        ranges(&d),
        [(0, 10_000), (10_000, 15_000), (15_000, 18_000)]
    );
    let on: Vec<_> = d.looks.iter().map(|k| (k.start_ms, k.end_ms)).collect();
    assert_eq!(on, [(10_000, 15_000), (10_500, 11_000), (15_000, 18_000)]);
}

#[test]
fn a_scene_goes_with_everything_on_it() {
    let mut d = doc();
    run(&mut d, json!({"op": "add_scene", "ms": 3000}));
    run(&mut d, json!({"op": "add_scene", "ms": 2000}));
    for (a, b) in [(9000, 9500), (10_000, 13_000), (13_000, 15_000)] {
        run(
            &mut d,
            json!({"op": "add_look", "look": "graphic", "start_ms": a, "end_ms": b}),
        );
    }
    let id = d.clips[1].id.clone();
    run(&mut d, json!({"op": "remove_clip", "id": id}));
    assert_eq!(ranges(&d), [(0, 10_000), (10_000, 12_000)]);
    let on: Vec<_> = d.looks.iter().map(|k| (k.start_ms, k.end_ms)).collect();
    assert_eq!(on, [(9000, 9500), (10_000, 12_000)]);
}

#[test]
fn trimming_the_recording_leaves_the_scenes_alone() {
    let mut d = doc();
    run(&mut d, json!({"op": "add_scene", "at_ms": 0, "ms": 3000}));
    run(
        &mut d,
        json!({"op": "set_trim", "in_ms": 1000, "out_ms": 8000}),
    );
    assert_eq!(ranges(&d), [(10_000, 13_000), (1000, 8000)]);
}

#[test]
fn what_stands_on_a_scene_lasts_until_a_hard_cut_and_melts_with_the_window() {
    let mut d = doc();
    run(&mut d, json!({"op": "add_scene", "at_ms": 0, "ms": 3000}));
    let look = json!({"op": "add_look", "look": "graphic", "start_ms": 10_000, "end_ms": 12_970});
    run(&mut d, look);
    let on = |d: &EditDoc| {
        let map = crate::export::remap::TimeMap::of(d, 10_000);
        let k = crate::edit::remap_doc::remap_doc(d, &map).looks.remove(0);
        (k.start_ms, k.end_ms, k.flush)
    };
    assert_eq!(on(&d), (0, 3000, (false, true)));
    let id = d.clips[1].id.clone();
    run(
        &mut d,
        json!({"op": "update_clip", "id": id, "transition_in_ms": 400}),
    );
    assert_eq!(on(&d), (0, 3400, (false, false)));
    d.looks[0].end_ms = 12_000;
    assert_eq!(
        on(&d),
        (0, 2000, (false, false)),
        "it ends where it was put"
    );
}
