use super::*;
use crate::ai::plan::mapping::tests::Stage;
use crate::edit::ops::api::apply;
use crate::edit::text::{TextAnchor, TextKind, TextSize};

const CLIP: u32 = 20_000;

fn one(s: &Stage, edit: &str) -> AiProposal {
    let mut p = s.edits(edit);
    assert_eq!(p.len(), 1, "{p:?}");
    p.remove(0)
}
fn asked() -> Stage {
    Stage::default()
}
fn with_click() -> Stage {
    Stage {
        clicks: vec![ClickAt {
            t_ms: 3_000,
            x: 0.5,
            y: 0.5,
        }],
        ..Default::default()
    }
}
fn holding(op: EditOp) -> Stage {
    let mut s = asked();
    apply(&mut s.doc, op);
    s
}
fn spans(p: &[AiProposal]) -> Vec<(u32, u32)> {
    p.iter().map(|x| (x.at_ms, x.at_ms + x.dur_ms)).collect()
}

#[test]
fn times_outside_the_clip_are_refused_and_a_rounded_end_is_not() {
    let s = asked();
    for bad in [
        "19.9,\"to\":21.9",
        "25,\"to\":26",
        "-2,\"to\":3",
        "5,\"to\":5",
        "8,\"to\":4",
        "1,\"to\":4294967295",
        "1e300,\"to\":2e300",
    ] {
        let e = format!(r#"{{"kind":"cut","from":{bad},"why":""}}"#);
        assert!(s.edits(&e).is_empty(), "{bad}");
    }
    let p = one(&s, r#"{"kind":"cut","from":15,"to":20.4,"why":""}"#);
    assert_eq!((p.at_ms, p.dur_ms), (15_000, 5_000));
}

#[test]
fn only_a_request_may_make_a_zoom_long_or_very_close() {
    let e = r#"{"kind":"zoom","from":2,"to":15,"scale":9,"why":""}"#;
    let mut s = asked();
    let p = one(&s, e);
    assert_eq!(p.dur_ms, 13_000);
    assert!(matches!(p.ops[0], EditOp::AddZoomFull { scale, .. } if scale == ASKED_MAX_SCALE));
    s.asked = false;
    let p = one(&s, e);
    assert_eq!(p.dur_ms, 6_000);
    assert!(matches!(p.ops[0], EditOp::AddZoomFull { scale, .. } if scale == MAX_SCALE));
}

#[test]
fn looking_over_a_zoom_snaps_to_the_click_a_second_away_and_borrows_its_point() {
    let mut s = with_click();
    s.asked = false;
    let p = one(&s, r#"{"kind":"zoom","from":3.6,"to":5.1,"why":""}"#);
    assert_eq!((p.at_ms, p.dur_ms), (3_000 - PRE_ROLL_MS, 1_500));
    assert!(matches!(&p.ops[1],
        EditOp::UpdateZoom { target: Some(ZoomTarget::Fixed { x, y }), .. } if (*x, *y) == (0.5, 0.5)));
    let far = one(&s, r#"{"kind":"zoom","from":12,"to":13.5,"why":""}"#);
    assert_eq!(
        (far.at_ms, far.ops.len()),
        (12_000, 1),
        "follows the pointer"
    );
}

#[test]
fn a_moment_the_user_named_is_kept_and_only_the_point_is_borrowed() {
    let p = one(
        &with_click(),
        r#"{"kind":"zoom","from":3.6,"to":5.1,"why":""}"#,
    );
    assert_eq!(p.at_ms, 3_600);
    assert_eq!(p.ops.len(), 2);
    let on_it = one(&with_click(), r#"{"kind":"zoom","from":3,"to":5,"why":""}"#);
    assert_eq!(on_it.at_ms, 3_000 - PRE_ROLL_MS);
}

#[test]
fn a_zooms_box_sets_its_aim_and_its_size_and_a_box_off_the_frame_does_neither() {
    let zoom = |rect: &str| {
        let e = format!(r#"{{"kind":"zoom","from":3.2,"to":5,"rect":{rect},"why":""}}"#);
        one(&with_click(), &e)
    };
    let scale = |p: &AiProposal| match p.ops[0] {
        EditOp::AddZoomFull { scale, .. } => scale,
        ref o => panic!("{o:?}"),
    };
    let tight = zoom("[0.0,0.0,0.05,0.05]");
    assert_eq!(scale(&tight), MAX_SCALE);
    assert!(matches!(&tight.ops[1],
        EditOp::UpdateZoom { target: Some(ZoomTarget::Fixed { x, .. }), .. } if (*x - 0.025).abs() < 1e-4));
    assert_eq!(scale(&zoom("[0.0,0.0,0.9,0.9]")), MIN_SCALE);
    let off = zoom("[0.8,0.9,0.5,0.5]");
    assert!(off.rect.is_none() && scale(&off) == 2.0);
}

#[test]
fn a_box_around_the_whole_frame_aims_a_zoom_nowhere_so_the_click_decides() {
    let whole = r#"{"kind":"zoom","from":3.2,"to":6,"rect":[0,0,1,1],"scale":2.5,"why":""}"#;
    let mut s = with_click();
    let c = s.clicks[0];
    let p = one(&s, whole);
    assert_eq!(p.rect, None);
    assert!(matches!(
        p.ops[1],
        EditOp::UpdateZoom { target: Some(ZoomTarget::Fixed { x, y }), .. } if (x, y) == (c.x, c.y)
    ));
    s.clicks.clear();
    assert_eq!(one(&s, whole).ops.len(), 1, "it follows the pointer");
}

#[test]
fn a_new_zoom_or_layout_shrinks_into_the_free_space_or_goes() {
    let s = holding(EditOp::AddZoom {
        at_ms: 5_000,
        dur_ms: 3_000,
    });
    let at = |from: f32, to: f32| {
        spans(&s.edits(&format!(
            r#"{{"kind":"zoom","from":{from},"to":{to},"why":""}}"#
        )))
    };
    assert_eq!(at(3.0, 6.0), [(3_000, 5_000)]);
    assert_eq!(at(4.0, 12.0), [(8_000, 12_000)]);
    assert!(at(5.5, 7.0).is_empty(), "all of it is taken");
    assert!(at(4.7, 7.0).is_empty(), "300 ms is too little to be a zoom");
    let s = holding(EditOp::AddLayoutSeg {
        at_ms: 5_000,
        dur_ms: 3_000,
        layout: "camera".into(),
        transition_out_ms: None,
        easing_out: None,
    });
    let p = s.edits(r#"{"kind":"layout","from":2,"to":7,"layout":"presenter","why":""}"#);
    assert_eq!(spans(&p), [(2_000, 5_000)]);
}

#[test]
fn a_cut_or_a_speed_goes_around_what_is_there_and_covers_the_rest() {
    let cut = EditOp::AddCut {
        start_ms: 8_000,
        end_ms: 10_000,
    };
    let p = holding(cut).edits(r#"{"kind":"cut","from":4,"to":15,"why":""}"#);
    assert_eq!(spans(&p), [(4_000, 8_000), (10_000, 15_000)]);
    assert_eq!(
        p[0].ops,
        [EditOp::AddCuts {
            spans: vec![(4_000, 8_000)]
        }]
    );
    let speed = EditOp::SetSpeed {
        start_ms: 8_000,
        end_ms: 10_000,
        factor: 2.0,
    };
    let p = holding(speed).edits(r#"{"kind":"speed","from":7.5,"to":15,"factor":3,"why":""}"#);
    assert_eq!(spans(&p), [(10_000, 15_000)], "half a second is dropped");
}

#[test]
fn removing_something_makes_its_place_free_and_runs_first() {
    let s = holding(EditOp::SetSpeed {
        start_ms: 8_000,
        end_ms: 12_000,
        factor: 2.0,
    });
    let p = s.edits(
        r#"{"kind":"speed","from":6,"to":12,"factor":4,"why":""},{"kind":"remove","id":"s1","why":""}"#,
    );
    assert_eq!(spans(&p), [(8_000, 12_000), (6_000, 12_000)]);
    let mut doc = s.doc.clone();
    for op in p.into_iter().flat_map(|p| p.ops) {
        apply(&mut doc, op);
    }
    let left: Vec<_> = doc.speed.iter().map(|s| (s.start_ms, s.end_ms)).collect();
    assert_eq!(left, [(6_000, 12_000)]);
}

#[test]
fn a_speed_needs_a_factor_that_does_something_and_stays_in_range() {
    let factor = |f: &str| {
        let e = format!(r#"{{"kind":"speed","from":8,"to":14{f},"why":""}}"#);
        asked().edits(&e).first().map(|p| match p.ops[0] {
            EditOp::SetSpeed { factor, .. } => factor,
            ref o => panic!("{o:?}"),
        })
    };
    assert_eq!(factor(""), None);
    assert_eq!(factor(r#","factor":1"#), None);
    assert_eq!(factor(r#","factor":-2"#), None);
    assert_eq!(factor(r#","factor":40"#), Some(FACTOR_MAX as f32));
    assert_eq!(factor(r#","factor":0.01"#), Some(FACTOR_MIN as f32));
}

#[test]
fn a_layout_back_to_the_screen_is_not_worth_proposing() {
    let layout = |l: &str| {
        let e = format!(r#"{{"kind":"layout","from":1,"to":4,"layout":"{l}","why":""}}"#);
        asked().edits(&e).len()
    };
    assert_eq!((layout("screen"), layout("nonsense")), (0, 0));
    for l in LAYOUTS {
        assert_eq!(layout(l), 1);
    }
}

#[test]
fn a_text_brings_its_words_its_place_and_its_size() {
    let e = r#"{"kind":"text","from":0,"to":3,"style":"title","words":" Welcome  back ","place":"top_left","size":"xl","why":"hello"}"#;
    let p = one(&asked(), e);
    assert_eq!((p.kind, p.at_ms, p.dur_ms), (ProposalKind::Text, 0, 3_000));
    let mut doc = asked().doc;
    let id = "t0";
    for op in p.ops {
        apply(&mut doc, crate::ai::live_tests::with_id(op, id));
    }
    let t = &doc.texts[0];
    assert_eq!((t.text.as_str(), t.kind), ("Welcome back", TextKind::Title));
    assert_eq!((t.pos, t.size), (TextAnchor::TopLeft, TextSize::Xl));
}

#[test]
fn a_lower_third_never_keeps_the_sample_second_line() {
    let e = |more: &str| {
        format!(
            r#"{{"kind":"text","from":0,"to":3,"style":"lower_third","words":"Ana"{more},"why":""}}"#
        )
    };
    let sub = |more: &str| match &one(&asked(), &e(more)).ops[1] {
        EditOp::UpdateText { sub, pos, .. } => (sub.clone(), *pos),
        o => panic!("{o:?}"),
    };
    assert_eq!(sub(""), (Some(None), None), "its own place stays");
    assert_eq!(sub(r#","sub":"Host""#).0, Some(Some("Host".into())));
}

#[test]
fn a_text_without_words_is_nothing_and_a_long_one_is_cut_to_the_limit() {
    let text = |w: &str| {
        asked().edits(&format!(
            r#"{{"kind":"text","from":0,"to":3,"style":"title","words":"{w}","why":""}}"#
        ))
    };
    assert!(text("  ").is_empty());
    let p = text(&"a".repeat(900));
    assert!(matches!(&p[0].ops[1],
        EditOp::UpdateText { text: Some(t), .. } if t.chars().count() == 200));
}

#[test]
fn blur_and_highlight_need_a_box_and_carry_it() {
    let e = |kind: &str, rect: &str| {
        format!(r#"{{"kind":"{kind}","from":2,"to":6{rect},"strength":100,"why":""}}"#)
    };
    let boxed = r#","rect":[0.4,0.4,0.2,0.1]"#;
    for kind in ["blur", "highlight", "spotlight"] {
        assert!(asked().edits(&e(kind, "")).is_empty(), "{kind}");
        assert!(asked()
            .edits(&e(kind, r#","rect":[0.9,0.4,0.2,0.1]"#))
            .is_empty());
    }
    let blur = one(&asked(), &e("blur", boxed));
    assert!(matches!(
        blur.ops[0],
        EditOp::AddEffect {
            kind: EffectKind::Blur,
            start_ms: 2_000,
            end_ms: 6_000,
            ..
        }
    ));
    assert!(matches!(&blur.ops[1],
        EditOp::UpdateEffect { id, rect: Some(r), strength: Some(s), dim: None, .. }
        if id == NEW_ID && *r == [0.4, 0.4, 0.2, 0.1] && *s == STRENGTH_RANGE.1));
    let high = one(&asked(), &e("highlight", boxed));
    assert!(matches!(&high.ops[1],
        EditOp::UpdateEffect { rect: Some(_), strength: None, dim: Some(d), .. } if *d == 0.9));
    let spot = one(&asked(), &e("spotlight", boxed));
    assert!(matches!(&spot.ops[1],
        EditOp::UpdateEffect { radius: Some(r), rect: None, .. } if (*r - 0.10).abs() < 1e-4));
}

#[test]
fn a_trim_keeps_the_open_end_open_and_a_trim_of_nothing_is_nothing() {
    let trim = |from: f32, to: f32| {
        asked()
            .edits(&format!(
                r#"{{"kind":"trim","from":{from},"to":{to},"why":""}}"#
            ))
            .first()
            .map(|p| match p.ops[0] {
                EditOp::SetTrim { in_ms, out_ms } => (in_ms, out_ms),
                ref o => panic!("{o:?}"),
            })
    };
    assert_eq!(trim(2.0, 20.0), Some((2_000, 0)));
    assert_eq!(trim(2.0, 0.0), Some((2_000, 0)));
    assert_eq!(trim(2.0, 15.0), Some((2_000, 15_000)));
    assert_eq!(trim(0.0, 20.0), None);
    assert_eq!(trim(9.0, 3.0), None);
    assert_eq!(CLIP, asked().dur_ms);
}
