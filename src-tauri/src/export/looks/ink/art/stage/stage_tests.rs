use super::*;
use crate::edit::art::{patched, Art};
use crate::export::looks::ink::art::part::sheet;
use crate::export::looks::ink::pen::{Ink, Page, Pen};
use serde_json::{json, Value};
use std::sync::Mutex;

pub fn art(parts: Value) -> Art {
    patched(
        &Art::default(),
        &json!({ "size": [1600, 900], "parts": parts }),
    )
    .unwrap()
}

// INVARIANT: one at a time. Pictures wait in a store with room for a few frames, and many large ones at the same moment
// would push each other out before they are on the sheet.
pub fn drawn(art: &Art, t: f32) -> Ink {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let mut pen = Pen::new(Page::of(
        [1920.0, 1080.0],
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    ));
    let still = Default::default();
    pen.scale(1.2, 1.2);
    let l = Live::of(art, t, 8.0);
    sheet(&mut pen, &l, None, (None, &still), Default::default());
    pen.done()
}

// How much there is to see in the picture of a stage, and where its middle is.
pub fn seen(art: &Art, t: f32) -> (f32, [f32; 2]) {
    let ink = drawn(art, t);
    let p = &ink.atlas.pictures;
    let w = p.size.0.max(1) as usize;
    let (mut sum, mut at) = (0.0, [0.0f32; 2]);
    for (i, c) in p.data.chunks_exact(4).enumerate() {
        let a = c[3] as f32 / 255.0;
        let (x, y) = (i % w, i / w);
        sum += a;
        at = [at[0] + a * x as f32, at[1] + a * y as f32];
    }
    (sum, at.map(|v| v / sum.max(1e-6)))
}

fn cube(more: Value) -> Value {
    let mut c = json!({"id": "a", "kind": "box", "x": 700, "y": 350, "w": 200, "h": 200});
    let more = more.as_object().unwrap().clone();
    c.as_object_mut().unwrap().extend(more);
    json!([{"id": "s", "kind": "stage", "w": 1600, "h": 900, "parts": [c]}])
}

#[test]
fn things_stand_where_flat_parts_would() {
    let (much, mid) = seen(&art(cube(json!({}))), 1.0);
    assert!(much > 100.0, "{much}");
    let (_, left) = seen(&art(cube(json!({"x": 500}))), 1.0);
    let (_, high) = seen(&art(cube(json!({"y": 150}))), 1.0);
    assert!(left[0] < mid[0] - 10.0 && (left[1] - mid[1]).abs() < 3.0);
    assert!(high[1] < mid[1] - 10.0 && (high[0] - mid[0]).abs() < 3.0);
    let (near, _) = seen(&art(cube(json!({"z": 300}))), 1.0);
    assert!(near > much * 1.1, "{near} {much}");
}

#[test]
fn every_kind_has_a_body() {
    let all = [
        json!({"kind": "box", "w": 300, "h": 200, "round": 30}),
        json!({"kind": "box", "w": 300, "h": 200, "line": "ink", "thick": 20}),
        json!({"kind": "oval", "w": 300, "h": 200}),
        json!({"kind": "line", "points": [[0, 0], [200, 100], [400, 0]], "tips": ["dot", "arrow"], "line": "accent"}),
        json!({"kind": "path", "d": "M0 0h300v200h-300z M60 60v80h180v-80z", "fill": "accent"}),
        json!({"kind": "words", "text": "Tide & 8", "size": 200}),
        json!({"kind": "icon", "icon": "rocket", "w": 300}),
        json!({"kind": "icon", "icon": "star-filled", "w": 300}),
        json!({"kind": "solid", "shape": "capsule", "w": 200, "h": 400}),
        json!({"kind": "solid", "shape": "tube", "w": 200, "h": 400, "thick": 40}),
        json!({"kind": "solid", "shape": "cone", "w": 200, "h": 400}),
        json!({"kind": "solid", "shape": "ring", "w": 300, "h": 300}),
        json!({"kind": "solid", "shape": "ball", "w": 300, "h": 300, "stuff": "glass"}),
        json!({"kind": "solid", "shape": "turned", "w": 300, "h": 300, "points": [[0, 0], [100, 40], [60, 200], [0, 260]]}),
    ];
    for one in all {
        let name = one.to_string();
        let mut one = one;
        (one["x"], one["y"]) = (json!(650), json!(300));
        let own = art(json!([{"kind": "stage", "parts": [one]}]));
        let (much, _) = seen(&own, 1.0);
        assert!(much > 60.0, "{name}: {much}");
    }
}

#[test]
fn a_body_needs_no_stage() {
    let own =
        art(json!([{"kind": "solid", "shape": "cone", "x": 600, "y": 300, "w": 200, "h": 300}]));
    assert!(seen(&own, 1.0).0 > 100.0);
}

#[test]
fn a_stage_that_stands_still_is_drawn_once() {
    let still = art(cube(json!({"flip": 30})));
    assert_eq!(drawn(&still, 1.0).atlas.id, drawn(&still, 1.5).atlas.id);
    let turns = art(cube(json!({"flip": "t * 40"})));
    assert_ne!(drawn(&turns, 1.0).atlas.id, drawn(&turns, 1.5).atlas.id);
}

#[test]
fn things_come_and_go_one_after_another() {
    let own = art(json!([{
        "kind": "stage", "come": {"how": "pop", "at": 0.5, "secs": 0.4, "each": 0.5},
        "parts": [
            {"kind": "box", "x": 300, "y": 300, "w": 200, "h": 200},
            {"kind": "box", "x": 900, "y": 300, "w": 200, "h": 200}
        ]
    }]));
    let much = [0.2, 1.0, 1.6].map(|t| seen(&own, t).0);
    assert_eq!(much[0], 0.0);
    assert!(much[1] > 50.0 && much[2] > much[1] * 1.6, "{much:?}");
}

#[test]
fn a_row_of_bars_grows_with_its_table() {
    let own = patched(
        &Art::default(),
        &json!({"data": {"a": [["x", 1], ["y", 4]]}, "parts": [{
            "kind": "stage", "parts": [{
                "kind": "box", "x": 500, "w": 120, "h": "v / most * 400", "y": "700 - v / most * 400",
                "many": {"data": "a", "gap": 80}
            }]
        }]}),
    )
    .unwrap();
    let (much, mid) = seen(&own, 3.0);
    assert!(much > 100.0);
    let one = art(
        json!([{"kind": "stage", "parts": [{"kind": "box", "x": 500, "w": 120, "h": 400, "y": 300}]}]),
    );
    assert!(mid[0] > seen(&one, 3.0).1[0] + 10.0);
}

#[test]
fn a_wide_lens_and_huge_numbers_break_nothing() {
    for more in [
        json!({"w": 0}),
        json!({"w": 90000, "h": 90000}),
        json!({"z": 99999}),
        json!({"scale": 0}),
        json!({"round": 4000}),
        json!({"deep": 0}),
    ] {
        let mut own = cube(more);
        own[0]["eye"] = json!({"near": 1, "zoom": 50, "turn": 400});
        own[0]["floor"] = json!({});
        drawn(&art(own), 1.0);
    }
}

#[test]
fn a_piece_of_an_oval_is_a_piece_in_the_room_too() {
    let oval = |more: Value| {
        let mut c = json!({"kind": "oval", "x": 700, "y": 350, "w": 300, "h": 300, "deep": 30});
        let more = more.as_object().unwrap().clone();
        c.as_object_mut().unwrap().extend(more);
        art(json!([{"kind": "stage", "parts": [c]}]))
    };
    let (whole, _) = seen(&oval(json!({"part": 0.999})), 1.0);
    let (half, at) = seen(&oval(json!({"part": 0.5})), 1.0);
    let (_, mid) = seen(&oval(json!({})), 1.0);
    assert!((half / whole - 0.5).abs() < 0.12, "{half} of {whole}");
    assert!(at[0] > mid[0] + 10.0, "{at:?} {mid:?}");
    let ring = |part: f32| {
        seen(
            &oval(json!({"line": "ink", "thick": 20, "part": part})),
            1.0,
        )
        .0
    };
    assert!((ring(0.5) / ring(0.999) - 0.5).abs() < 0.15);
}

#[test]
fn a_floor_with_a_colour_fills_the_stage_also_when_nothing_stands_on_it() {
    let stage = |floor: Value, parts: Value, clip: bool| {
        art(
            json!([{"id": "s", "kind": "stage", "x": 400, "y": 200, "w": 800, "h": 500,
            "floor": floor, "clip": clip, "parts": parts}]),
        )
    };
    let (none, _) = seen(&stage(json!({}), json!([]), false), 1.0);
    assert_eq!(none, 0.0);
    for floor in [
        json!({"fill": "#e6e3dd"}),
        json!({"y": 420, "fill": "#e6e3dd", "mirror": 0.5}),
    ] {
        let (cut, _) = seen(&stage(floor.clone(), json!([]), true), 1.0);
        let whole = 800.0 * 500.0 * 1.44;
        assert!((cut / whole - 1.0).abs() < 0.02, "{cut} of {whole}");
        assert!(seen(&stage(floor, json!([]), false), 1.0).0 > cut);
    }
}

#[test]
fn the_floor_goes_on_to_the_edge_of_the_page_with_the_ground_of_its_drawing() {
    let much = |behind: Value| {
        let parts =
            json!([{"kind": "stage", "w": 1600, "h": 900, "floor": {"y": 700, "fill": "ground"}}]);
        let said = json!({"size": [1600, 900], "behind": behind, "parts": parts});
        let art = patched(&Art::default(), &said).unwrap();
        let mut pen = Pen::new(Page::of(
            [1080.0, 1920.0],
            [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        ));
        pen.shift(100.0, 700.0);
        pen.scale(0.55, 0.55);
        sheet(
            &mut pen,
            &Live::of(&art, 2.0, 8.0),
            None,
            (None, &Default::default()),
            Default::default(),
        );
        let ink = pen.done();
        let p = &ink.atlas.pictures;
        p.data
            .chunks_exact(4)
            .map(|c| c[3] as f32 / 255.0)
            .sum::<f32>()
            / (1080.0 * 1920.0)
    };
    let (page, own) = (much(json!({"tone": "ground", "much": 1})), much(json!({})));
    assert!(page > 0.99 && own < 0.4, "{page} and {own}");
}

#[test]
fn every_change_of_the_room_is_another_picture() {
    let name = |floor: Value, stuff: &str| {
        let mut own = cube(json!({ "stuff": stuff, "fill": "#808080" }));
        own[0]["floor"] = floor;
        let ink = drawn(&art(own), 1.0);
        ink.atlas.pictures.data.clone()
    };
    let one = name(json!({"y": 600, "fill": "#e6e3dd"}), "clay");
    for (floor, stuff) in [
        (json!({"y": 600}), "clay"),
        (json!({"y": 600, "fill": "#20242c"}), "clay"),
        (json!({"y": 600, "fill": "#e6e3dd", "mirror": 1}), "clay"),
        (json!({"y": 600, "fill": "#e6e3dd"}), "stone"),
        (json!({"y": 600, "fill": "#e6e3dd"}), "satin"),
    ] {
        assert!(one != name(floor.clone(), stuff), "{floor} {stuff}");
    }
}
