use crate::edit::model::EditDoc;
use crate::edit::ops::api::{apply, EditOp};

fn doc(json: &str) -> EditDoc {
    serde_json::from_str(&format!(
        r#"{{"version":2,"clip_ms":10000,"trim":{{"in_ms":0,"out_ms":0}},"zooms":[],"layout":[],{json}}}"#
    ))
    .unwrap()
}

fn run(d: &mut EditDoc, op: &str) {
    apply(d, serde_json::from_str::<EditOp>(op).unwrap());
}

fn speeds(d: &EditDoc) -> Vec<(&str, u32, u32, f32)> {
    d.speed
        .iter()
        .map(|s| (s.id.as_str(), s.start_ms, s.end_ms, s.factor))
        .collect()
}

fn cuts(d: &EditDoc) -> Vec<(&str, u32, u32)> {
    d.cuts
        .iter()
        .map(|c| (c.id.as_str(), c.start_ms, c.end_ms))
        .collect()
}

const ONE: &str = r#""speed":[{"id":"s0","start_ms":1000,"end_ms":6000,"factor":2.0}]"#;

#[test]
fn a_new_speed_part_inside_an_older_one_wins_and_the_older_one_keeps_both_sides() {
    let mut d = doc(ONE);
    run(
        &mut d,
        r#"{"op":"set_speed","start_ms":2000,"end_ms":3000,"factor":4.0}"#,
    );
    assert_eq!(
        speeds(&d),
        vec![
            ("s0", 1000, 2000, 2.0),
            ("s1", 2000, 3000, 4.0),
            ("s2", 3000, 6000, 2.0)
        ]
    );
}

#[test]
fn a_new_speed_part_over_either_end_of_an_older_one_only_takes_what_it_covers() {
    let mut d = doc(ONE);
    run(
        &mut d,
        r#"{"op":"set_speed","start_ms":500,"end_ms":2000,"factor":4.0}"#,
    );
    run(
        &mut d,
        r#"{"op":"set_speed","start_ms":5000,"end_ms":7000,"factor":0.5}"#,
    );
    assert_eq!(
        speeds(&d),
        vec![
            ("s1", 500, 2000, 4.0),
            ("s0", 2000, 5000, 2.0),
            ("s2", 5000, 7000, 0.5)
        ]
    );
}

#[test]
fn a_new_speed_part_with_the_same_start_as_an_older_one_is_not_lost() {
    let mut d = doc(ONE);
    run(
        &mut d,
        r#"{"op":"set_speed","start_ms":1000,"end_ms":3000,"factor":4.0}"#,
    );
    assert_eq!(
        speeds(&d),
        vec![("s1", 1000, 3000, 4.0), ("s0", 3000, 6000, 2.0)]
    );
}

#[test]
fn a_speed_part_dragged_onto_another_wins_where_they_meet() {
    let mut d = doc(
        r#""speed":[{"id":"s0","start_ms":1000,"end_ms":4000,"factor":2.0},
            {"id":"s1","start_ms":6000,"end_ms":7000,"factor":4.0}]"#,
    );
    run(
        &mut d,
        r#"{"op":"update_speed","id":"s1","start_ms":2000,"end_ms":3000}"#,
    );
    assert_eq!(
        speeds(&d),
        vec![
            ("s0", 1000, 2000, 2.0),
            ("s1", 2000, 3000, 4.0),
            ("s2", 3000, 4000, 2.0)
        ]
    );
}

#[test]
fn a_copied_speed_part_wins_over_the_one_it_lands_on() {
    let mut d = doc(ONE);
    run(
        &mut d,
        r#"{"op":"duplicate","items":[{"id":"s0","start_ms":4000}]}"#,
    );
    assert_eq!(
        speeds(&d),
        vec![("s0", 1000, 4000, 2.0), ("s1", 4000, 9000, 2.0)]
    );
}

#[test]
fn speed_parts_moved_together_keep_their_lengths() {
    let mut d = doc(
        r#""speed":[{"id":"s0","start_ms":0,"end_ms":4000,"factor":2.0},
            {"id":"s1","start_ms":4000,"end_ms":5000,"factor":4.0}]"#,
    );
    run(
        &mut d,
        r#"{"op":"batch","ops":[
            {"op":"update_speed","id":"s0","start_ms":1500,"end_ms":5500},
            {"op":"update_speed","id":"s1","start_ms":5500,"end_ms":6500}]}"#,
    );
    assert_eq!(
        speeds(&d),
        vec![("s0", 1500, 5500, 2.0), ("s1", 5500, 6500, 4.0)]
    );
}

#[test]
fn cuts_moved_together_do_not_swallow_each_other_on_the_way() {
    let mut d = doc(r#""cuts":[{"id":"c0","start_ms":0,"end_ms":1000},
            {"id":"c1","start_ms":2000,"end_ms":3000}]"#);
    run(
        &mut d,
        r#"{"op":"batch","ops":[
            {"op":"update_cut","id":"c0","start_ms":1500,"end_ms":2500},
            {"op":"update_cut","id":"c1","start_ms":3500,"end_ms":4500}]}"#,
    );
    assert_eq!(cuts(&d), vec![("c0", 1500, 2500), ("c1", 3500, 4500)]);
}

#[test]
fn a_cut_added_over_one_that_the_same_batch_removes_stays() {
    let mut d = doc(r#""cuts":[{"id":"c0","start_ms":1000,"end_ms":3000}]"#);
    run(
        &mut d,
        r#"{"op":"batch","ops":[
            {"op":"add_cut","start_ms":2000,"end_ms":4000},{"op":"remove_cut","id":"c0"}]}"#,
    );
    assert_eq!(cuts(&d), vec![("c1", 2000, 4000)]);
}

#[test]
fn zooms_effects_titles_and_layouts_are_never_touched_by_a_new_one_on_top() {
    let mut d = doc(
        r#""effects":[{"id":"e0","kind":"blur","start_ms":1000,"end_ms":6000}],
            "texts":[{"id":"t0","start_ms":1000,"end_ms":6000,"text":"Hi"}],
            "speed":[],"cuts":[]"#,
    );
    run(
        &mut d,
        r#"{"op":"batch","ops":[{"op":"add_zoom","at_ms":1000,"dur_ms":5000},
            {"op":"add_layout_seg","at_ms":0,"dur_ms":9000,"layout":"presenter"}]}"#,
    );
    let was = d.clone();
    run(
        &mut d,
        r#"{"op":"batch","ops":[{"op":"add_zoom","at_ms":2000,"dur_ms":1000},
            {"op":"add_layout_seg","at_ms":2000,"dur_ms":1000,"layout":"camera"},
            {"op":"add_effect","kind":"blur","start_ms":2000,"end_ms":3000},
            {"op":"add_text","at_ms":2000,"dur_ms":1000,"kind":"title"}]}"#,
    );
    assert_eq!(d.zooms[..1], was.zooms[..]);
    assert_eq!(d.layout[..1], was.layout[..]);
    assert_eq!(d.effects[..1], was.effects[..]);
    assert_eq!(d.texts[..1], was.texts[..]);
    assert_eq!(
        (
            d.zooms.len(),
            d.layout.len(),
            d.effects.len(),
            d.texts.len()
        ),
        (2, 2, 2, 2)
    );
}
