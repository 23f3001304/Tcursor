use super::tests::{art, drawn, seen};
use crate::edit::art::Art;
use serde_json::{json, Value};

// How many pixels of the picture are mostly red, green or blue.
fn tones(art: &Art, t: f32) -> [usize; 3] {
    let ink = drawn(art, t);
    let mut out = [0; 3];
    for c in ink.atlas.pictures.data.chunks_exact(4) {
        for i in 0..3 {
            let others = c[(i + 1) % 3].max(c[(i + 2) % 3]) as i32;
            out[i] += (c[i] as i32 > others + 90) as usize;
        }
    }
    out
}

fn stage(more: Value, parts: Value) -> Value {
    let mut s = json!({"id": "s", "kind": "stage", "w": 1600, "h": 900, "parts": parts});
    s.as_object_mut()
        .unwrap()
        .extend(more.as_object().unwrap().clone());
    s
}

#[test]
fn a_cut_opens_a_body_in_its_own_colour() {
    let cube = |cut: Value| {
        let part = json!({"kind": "box", "x": 600, "y": 250, "w": 400, "h": 400, "deep": 400,
            "fill": "#2040ff", "cut": cut});
        art(json!([stage(json!({"eye": {"turn": -30}}), json!([part]))]))
    };
    let whole = tones(&cube(json!({"z": 200, "fill": "#ff2010"})), 1.0);
    let half = tones(&cube(json!({"z": 0, "fill": "#ff2010"})), 1.0);
    let away = tones(&cube(json!({"z": -201, "fill": "#ff2010"})), 1.0);
    assert!(whole[0] < 30 && whole[2] > 3000, "{whole:?}");
    assert!(half[0] > 3000 && half[2] > 300, "{half:?}");
    assert_eq!(away, [0; 3]);
}

#[test]
fn a_cut_goes_through_a_group_and_can_travel() {
    let own = art(json!([stage(
        json!({}),
        json!([{
            "kind": "group", "x": 500, "y": 200, "w": 600, "h": 500,
            "cut": {"x": [[0, 320], [2, -320]], "fill": "#ff2010"},
            "parts": [
                {"kind": "box", "x": 0, "y": 0, "w": 250, "h": 500, "fill": "#2040ff"},
                {"kind": "box", "x": 350, "y": 0, "w": 250, "h": 500, "fill": "#10c030", "cut": {}}
            ]
        }])
    )]));
    let [first, last] = [0.0, 2.0].map(|t| tones(&own, t));
    assert!(first[2] > 3000 && first[1] > 3000);
    assert!(last[2] < 30, "{last:?}");
    assert!(last[1] + 40 > first[1], "one that says so stays whole");
}

#[test]
fn a_shell_is_hollow_only_where_it_is_open() {
    let ball = |more: Value| {
        let mut p = json!({"kind": "oval", "x": 600, "y": 250, "w": 400, "h": 400, "deep": 400,
            "fill": "#2040ff", "shell": 30});
        p.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        tones(&art(json!([stage(json!({}), json!([p]))])), 1.0)
    };
    let cut = |more: Value| ball(json!({ "cut": more }));
    let open = cut(json!({"z": 0, "fill": "#ff2010"}))[0];
    let full = ball(json!({"shell": 0, "cut": {"z": 0, "fill": "#ff2010"}}))[0];
    // A ring of 30 around a round of 200.
    let part = open as f32 / full as f32;
    assert!((part - 0.2775).abs() < 0.03, "{part}");
    assert_eq!(ball(json!({}))[0], 0);
}

#[test]
fn parts_move_apart_and_together_again() {
    let own = |much: Value| {
        let plate = |y: i32| json!({"kind": "box", "x": 600, "y": y, "w": 400, "h": 40});
        let group = json!({"kind": "group", "x": 0, "y": 0, "w": 1600, "h": 900,
            "apart": {"much": much, "gap": 100}, "parts": [plate(400), plate(440), plate(480)]});
        art(json!([stage(json!({}), json!([group]))]))
    };
    let high = |a: &Art| {
        let ink = drawn(a, 1.0);
        let p = &ink.atlas.pictures;
        let rows = p.data.chunks_exact(p.size.0 as usize * 4);
        let mut there = rows
            .enumerate()
            .filter(|(_, r)| r.chunks_exact(4).any(|c| c[3] > 200))
            .map(|(y, _)| y as f32);
        let first = there.next().unwrap();
        there.last().unwrap() - first
    };
    let (none, mid) = seen(&own(json!(0)), 1.0);
    let (_, there) = seen(&own(json!(1)), 1.0);
    let grown = high(&own(json!(1))) / high(&own(json!(0)));
    assert!((grown - 320.0 / 120.0).abs() < 0.15, "{grown}");
    assert!((mid[1] - there[1]).abs() < 2.0, "the middle stays");
    let still = art(json!([stage(
        json!({}),
        json!([{"kind": "box", "x": 600, "y": 400, "w": 400, "h": 120}])
    )]));
    assert!((none / seen(&still, 1.0).0 - 1.0).abs() < 0.05);
}

#[test]
fn a_label_holds_on_to_a_body_and_goes_when_that_is_hidden() {
    let own = |x: i32, more: Value| {
        let mut tag = json!({"kind": "box", "x": 100, "y": -200, "w": 200, "h": 60,
            "fill": "#2040ff", "pin": {"to": "a"}});
        tag.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        art(json!([
            stage(
                json!({}),
                json!([
                    {"id": "a", "kind": "box", "x": x, "y": 400, "w": 100, "h": 100},
                    {"id": "wall", "kind": "box", "x": 900, "y": 200, "z": 300, "w": 400, "h": 500}
                ])
            ),
            tag
        ]))
    };
    let quads = |a: &Art| drawn(a, 1.0).quads.len();
    let open = own(400, json!({}));
    let hidden = own(1050, json!({}));
    assert!(
        quads(&open) >= quads(&hidden) + 3,
        "a box, a line and a dot"
    );
    // It goes where the body goes.
    let at = |x: i32| {
        let ink = drawn(&own(x, json!({})), 1.0);
        ink.quads.last().unwrap().0[1][0]
    };
    let (a, b) = (at(300), at(500));
    let by = b - a;
    assert!((150.0..260.0).contains(&by), "{by}");
    // The spot is on the stage but the picture shows less of it: nothing is left at its edge.
    let gone = own(-160, json!({}));
    assert_eq!(quads(&gone), quads(&hidden));
}

#[test]
fn a_plate_is_as_large_as_its_words() {
    let wide = |text: &str| {
        let tag = json!({"kind": "words", "text": text, "x": 200, "y": -100, "size": 40,
            "pin": {"to": "a", "plate": "#2040ff"}});
        let a = art(json!([
            stage(
                json!({}),
                json!([{"id": "a", "kind": "box", "x": 700, "y": 400}])
            ),
            tag
        ]));
        // The only box with corners as round as those of a plate.
        let ink = drawn(&a, 1.0);
        let plate = ink
            .quads
            .iter()
            .find(|q| (q.0[4][0] - 0.42 * 40.0).abs() < 0.01);
        let [x0, _, x1, _] = plate.expect("a plate").0[2];
        x1 - x0
    };
    let (short, long) = (wide("Chip"), wide("The main processor"));
    assert!((90.0..170.0).contains(&short), "{short}");
    assert!(long > short * 2.5, "{long}");
}

#[test]
fn a_stream_never_ends_and_goes_along_its_line() {
    let own = art(json!([stage(
        json!({}),
        json!([
            {"id": "way", "kind": "line", "points": [[200, 450, -200], [800, 200, 0], [1400, 450, 200]], "alpha": 0},
            {"kind": "box", "w": 50, "h": 50, "deep": 50, "many": {"n": 12}, "along": "way",
             "stream": {"secs": 4, "loose": 0.5, "wide": 40}}
        ])
    )]));
    let much = [0.0, 1.3, 3.9, 7.7].map(|t| seen(&own, t).0);
    for m in much {
        assert!(m > 400.0 && (m / much[0] - 1.0).abs() < 0.35, "{much:?}");
    }
    let (_, mid) = seen(&own, 2.0);
    let flat = art(json!([stage(
        json!({}),
        json!([{"kind": "box", "x": 775, "y": 425, "w": 50, "h": 50}])
    )]));
    assert!(mid[1] < seen(&flat, 2.0).1[1] - 10.0, "over the middle");
}

#[test]
fn the_eye_goes_to_what_it_is_told() {
    let own = art(json!([stage(
        json!({"eye": {"near": 0.3, "drift": 0, "views": [
            {"at": 0, "on": "a", "size": 0.5},
            {"at": 1, "secs": 1, "on": "b", "size": 0.8, "turn": 20}
        ]}}),
        json!([
            {"id": "a", "kind": "box", "x": 100, "y": 400, "w": 200, "h": 200, "deep": 40, "fill": "#2040ff"},
            {"id": "b", "kind": "box", "x": 1300, "y": 200, "w": 100, "h": 100, "deep": 40, "fill": "#ff2010"}
        ])
    )]));
    let (first, last) = (tones(&own, 0.5), tones(&own, 2.5));
    // The stage is 1080 pixels high: half of it, and then most of it.
    assert!((260_000..320_000).contains(&first[2]), "{first:?}");
    assert!((640_000..860_000).contains(&last[0]), "{last:?}");
    assert_eq!(drawn(&own, 0.3).atlas.id, drawn(&own, 0.8).atlas.id);
}

#[test]
fn a_shallow_focus_and_a_shutter_make_edges_soft() {
    let own = |more: Value| {
        let mut s = stage(
            json!({"eye": {"near": 0.4}}),
            json!([
                {"id": "a", "kind": "box", "x": 300, "y": 300, "w": 200, "h": 300, "fill": "#2040ff"},
                {"id": "b", "kind": "box", "x": "900 + t * 900", "y": 300, "z": -600, "w": 300, "h": 300, "fill": "#ff2010"}
            ]),
        );
        for (k, v) in more.as_object().unwrap() {
            match k.as_str() {
                "shutter" => s[k] = v.clone(),
                _ => s["eye"][k] = v.clone(),
            }
        }
        art(json!([s]))
    };
    // Pixels that are there only in part.
    let soft = |a: &Art| {
        let ink = drawn(a, 0.1);
        let all = ink.atlas.pictures.data.chunks_exact(4);
        all.filter(|c| c[3] > 8 && c[3] < 247).count()
    };
    let sharp = soft(&own(json!({})));
    assert!(soft(&own(json!({"focus": 1, "sharp": "a"}))) > sharp * 4);
    assert!(soft(&own(json!({"shutter": 1}))) > sharp * 2);
}

// How wide and high what can be seen is, in pixels.
fn extent(a: &Art) -> [f32; 2] {
    let ink = drawn(a, 1.0);
    let p = &ink.atlas.pictures;
    let w = p.size.0 as usize;
    let there = (0..p.data.len() / 4).filter(|i| p.data[i * 4 + 3] > 128);
    let none = [[usize::MAX, 0]; 2];
    let ends = there.fold(none, |e, i| {
        let at = [i % w, i / w];
        [0, 1].map(|k| [e[k][0].min(at[k]), e[k][1].max(at[k])])
    });
    ends.map(|[a, b]| (b - a) as f32)
}

#[test]
fn a_view_shows_all_of_a_deep_row_seen_from_close_by() {
    let plate = json!({"id": "plate", "kind": "box", "z": "-i * 340", "w": 900, "h": 560,
        "many": {"n": 6, "lay": "still"}});
    let all = json!({"id": "all", "kind": "group", "x": 350, "y": 170, "w": 900, "h": 560,
        "parts": [plate]});
    let eye = json!({"eye": {"drift": 0, "views": [
        {"at": 0, "on": "all", "near": 0.6, "turn": -50, "tip": 16, "size": 1}]}});
    let own = extent(&art(json!([stage(eye, json!([all]))])));
    let page = json!([{"kind": "box", "w": 1600, "h": 900}]);
    let page = extent(&art(json!([stage(json!({}), page)])));
    let part = [own[0] / page[0], own[1] / page[1]];
    assert!(part.iter().all(|v| *v < 1.01), "{part:?}");
    assert!(part[0].max(part[1]) > 0.8, "{part:?}");
}

#[test]
fn a_view_finds_the_first_copy_that_is_there() {
    let own = |on: &str| {
        let peak = json!({"id": "peak", "kind": "box", "x": "200 + 500 * i", "y": 400, "w": 100,
            "h": 100, "alpha": "step(1.5, i)", "many": {"n": 3, "lay": "still"}});
        let eye = json!({"eye": {"drift": 0, "views": [{"at": 0, "on": on, "size": 0.3}]}});
        seen(&art(json!([stage(eye, json!([peak]))])), 1.0)
    };
    let (many, mid) = own("peak");
    let (same, there) = own("peak:3");
    assert!(many > 1000.0 && (many - same).abs() < 1.0);
    assert!((mid[0] - there[0]).abs() < 1.0);
    let away = own("peak:1").1[0] - there[0];
    assert!(away.abs() > 50.0, "one that is not there moves no eye");
}

#[test]
fn a_view_beside_a_thing_still_shows_all_of_it() {
    let own = |x: i32| {
        let part = json!({"id": "a", "kind": "box", "x": 600, "y": 250, "w": 400, "h": 400});
        let eye = json!({"eye": {"drift": 0, "views": [
            {"at": 0, "on": "a", "x": x, "near": 0, "size": 1}]}});
        extent(&art(json!([stage(eye, json!([part]))])))
    };
    let (on, beside) = (own(0), own(900));
    assert!((beside[0] / beside[1] - 1.0).abs() < 0.02, "{beside:?}");
    assert!(beside[0] < on[0] * 0.9, "{on:?} {beside:?}");
}

#[test]
fn an_eye_stays_where_it_is_when_all_it_looks_at_is_cut_away() {
    let own = |z: i32| {
        let part = json!({"id": "a", "kind": "group", "x": 600, "y": 250, "w": 400, "h": 400,
            "cut": {"z": z, "fill": "#2040ff"},
            "parts": [{"kind": "box", "w": 400, "h": 400, "deep": 600}]});
        let mark = json!({"kind": "box", "x": 750, "y": 100, "w": 100, "h": 80, "fill": "#ff2010"});
        let eye = json!({"eye": {"drift": 0, "views": [
            {"at": 0, "on": "a", "near": 0.6, "size": 0.5}]}});
        tones(&art(json!([stage(eye, json!([part, mark]))])), 1.0)[0] as f32
    };
    let (last, gone) = (own(-299), own(-301));
    assert!(
        last > 500.0 && (gone / last - 1.0).abs() < 0.01,
        "{last} {gone}"
    );
}
