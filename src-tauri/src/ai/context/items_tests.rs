use super::*;
use crate::edit::captions::Caption;
use crate::edit::model::{Cut, LayoutSeg, Trim};
use crate::edit::ops::api::{apply, EditOp};
use crate::edit::text::TextKind;

pub(crate) fn doc() -> EditDoc {
    let mut d = EditDoc {
        clip_ms: 60_000,
        ..Default::default()
    };
    for (at_ms, dur_ms) in [(20_000, 3_000), (4_000, 3_000)] {
        let zoom = EditOp::AddZoomFull {
            at_ms,
            dur_ms,
            scale: 2.0,
        };
        apply(&mut d, zoom);
    }
    let title = |kind| EditOp::AddText {
        at_ms: 0,
        dur_ms: 3_000,
        kind,
        layer: None,
    };
    apply(&mut d, title(TextKind::Title));
    let effect = |kind, start_ms| EditOp::AddEffect {
        kind,
        start_ms,
        end_ms: start_ms + 2_000,
        layer: None,
    };
    apply(&mut d, effect(EffectKind::Blur, 30_000));
    apply(&mut d, effect(EffectKind::Spotlight, 34_000));
    let speed = EditOp::SetSpeed {
        start_ms: 40_000,
        end_ms: 45_000,
        factor: 2.5,
    };
    apply(&mut d, speed);
    d.cuts = vec![Cut {
        id: "c0".into(),
        start_ms: 50_000,
        end_ms: 52_000,
    }];
    d
}

#[test]
fn every_edit_has_a_line_with_a_short_handle_and_its_main_value() {
    let items = Items::of(&doc(), 60_000, &[]);
    assert_eq!(
        items.lines().trim().lines().collect::<Vec<_>>(),
        [
            "t1 0.0-3.0s title \"Your title\", place mid_center, size l",
            "z1 4.0-7.0s zoom, scale 2, glide 0.35, follows the pointer",
            "z2 20.0-23.0s zoom, scale 2, glide 0.35, follows the pointer",
            "b1 30.0-32.0s blur, strength 15, over [0.35,0.40,0.30,0.20]",
            "p1 34.0-36.0s spotlight, strength 60, follows the pointer",
            "s1 40.0-45.0s speed 2.5x",
            "c1 50.0-52.0s cut out",
        ]
    );
}

#[test]
fn a_handle_leads_back_to_the_real_id_and_an_invented_one_leads_nowhere() {
    let items = Items::of(&doc(), 60_000, &[]);
    assert_eq!(items.find("z1").unwrap().id, "z1");
    assert_eq!(items.find("z2").unwrap().id, "z0");
    assert_eq!(items.find(" b1 ").unwrap().kind, ItemKind::Mask);
    for invented in ["z0", "z3", "e0", ""] {
        assert!(items.find(invented).is_none(), "{invented}");
    }
}

#[test]
fn what_the_user_picked_is_marked() {
    let items = Items::of(&doc(), 60_000, &["z0".into(), "cut:c0".into()]);
    let picked: Vec<&str> = items.picked().map(|i| i.handle.as_str()).collect();
    assert_eq!(picked, ["z2", "c1"]);
    assert!(items.lines().contains("cut out (picked)"));
}

#[test]
fn a_caption_is_listed_only_when_picked_and_only_by_its_full_name() {
    let mut d = doc();
    d.captions = vec![Caption {
        id: "c0".into(),
        start_ms: 1_000,
        end_ms: 2_000,
        text: "helo".into(),
        words: vec![],
    }];
    let handles = |sel: &str| {
        let items = Items::of(&d, 60_000, &[sel.to_string()]);
        items.picked().map(|i| i.handle.clone()).collect::<Vec<_>>()
    };
    assert_eq!(handles("c0"), ["c1"], "a bare c0 is the cut");
    assert_eq!(handles("caption:c0"), ["a1"]);
}

#[test]
fn the_plain_screen_is_no_edit_and_a_trim_is_one_only_when_it_drops_something() {
    let mut d = EditDoc::default();
    let seg = |id: &str, layout: &str| LayoutSeg {
        id: id.into(),
        start_ms: 0,
        end_ms: 9_000,
        layout: layout.into(),
        transition_ms: 350,
        easing: "smooth".into(),
        transition_out_ms: 350,
        easing_out: "smooth".into(),
        arrangement: None,
    };
    d.layout = vec![seg("l0", "screen")];
    d.trim = Trim {
        in_ms: 0,
        out_ms: 9_000,
    };
    assert!(Items::of(&d, 9_000, &[]).is_empty());
    d.layout.push(seg("l1", "presenter"));
    d.trim.in_ms = 1_500;
    assert_eq!(
        Items::of(&d, 9_000, &[]).lines(),
        "\nl1 0.0-9.0s layout presenter\ntrim 1.5-9.0s trim, only this is kept"
    );
}
