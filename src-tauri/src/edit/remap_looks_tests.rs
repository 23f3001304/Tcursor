use super::*;
use crate::edit::clip::Clip;
use crate::edit::model::*;
use crate::export::remap::tests::fixture as map;
use crate::export::remap::TimeMap;

fn look(id: &str, start_ms: u32, end_ms: u32) -> Look {
    serde_json::from_value(serde_json::json!({
        "id": id, "look": "tilt", "start_ms": start_ms, "end_ms": end_ms
    }))
    .unwrap()
}

fn spans(d: &EditDoc, map: &TimeMap) -> Vec<(String, u32, u32)> {
    let looks = remap_doc(d, map).looks;
    looks
        .into_iter()
        .map(|k| (k.id, k.start_ms, k.end_ms))
        .collect()
}

#[test]
fn a_look_over_a_cut_stays_one_block_and_one_inside_it_goes() {
    let mut d = EditDoc::default();
    d.looks = vec![look("look0", 800, 2200), look("look1", 1100, 1900)];
    assert_eq!(spans(&d, &map()), [("look0".to_string(), 300, 700)]);
}

#[test]
fn a_look_for_the_whole_video_covers_all_that_is_left_of_it() {
    let mut d = EditDoc::default();
    let mut whole = look("look0", 0, 0);
    whole.whole = true;
    d.looks = vec![whole];
    assert_eq!(
        spans(&d, &map()),
        [("look0".to_string(), 0, map().out_dur_ms())]
    );
}

#[test]
fn a_look_on_two_clips_that_were_moved_apart_plays_in_both_places() {
    let clip = |id: &str, src_in_ms, src_out_ms| Clip {
        id: id.into(),
        src_in_ms,
        src_out_ms,
        transition_in_ms: 0,
    };
    let clips = [
        clip("cl0", 3000, 6000),
        clip("cl1", 6000, 9000),
        clip("cl2", 0, 3000),
    ];
    let map = TimeMap::build(&Trim::default(), &[], &[], &clips, 9000);
    let mut d = EditDoc::default();
    d.looks = vec![look("look0", 2000, 4000)];
    let got = spans(&d, &map);
    assert_eq!(
        got,
        [
            ("look0".to_string(), 0, 1000),
            ("look0".to_string(), 8000, 9000)
        ]
    );
}
