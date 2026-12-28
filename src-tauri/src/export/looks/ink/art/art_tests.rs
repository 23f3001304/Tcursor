use super::live::come::leaving;
use super::live::Live;
use super::part::sheet;
use super::{fading, hidden, lasts};
use crate::edit::art::{patched, Art};
use crate::export::looks::ink::pen::{Ink, Page, Pen, Quad};
use serde_json::{json, Value};

fn drawn(parts: Value, t: f32) -> Ink {
    whole(json!({ "parts": parts }), t)
}

fn whole(art: Value, t: f32) -> Ink {
    let art = patched(&Art::default(), &art).unwrap();
    let mut pen = Pen::new(Page::of(
        [1600.0, 900.0],
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    ));
    let l = Live::of(&art, t, 8.0);
    let ties = Default::default();
    sheet(&mut pen, &l, None, (None, &Default::default()), ties);
    pen.done()
}

#[test]
fn what_is_drawn_in_is_not_there_before() {
    let come = json!({"how": "draw", "at": 1.0, "secs": 0.5});
    for part in [
        json!({"kind": "box", "w": 100, "h": 100, "fill": "accent"}),
        json!({"kind": "box", "w": 100, "h": 100, "fill": "accent", "line": "ink"}),
        json!({"kind": "words", "text": "Hello"}),
        json!({"kind": "group", "parts": [{"kind": "oval", "fill": "accent"}]}),
        json!({"kind": "path", "d": "M0 0h50v50z", "fill": "accent"}),
        json!({"kind": "line", "points": [[0, 0], [90, 90]], "line": "ink"}),
        json!({"kind": "icon", "icon": "star-filled"}),
    ] {
        let name = part.to_string();
        let mut part = part;
        part["come"] = come.clone();
        let seen = |t: f32| drawn(json!([part.clone()]), t).quads.len();
        assert_eq!(seen(0.5), 0, "{name}");
        assert!(seen(3.0) > 0, "{name}");
    }
}

#[test]
fn the_recording_does_not_shine_through_a_drawing_that_leaves() {
    let art = json!({"behind": {"tone": "ground", "much": 1}});
    let art = patched(&Art::default(), &art).unwrap();
    let (b, shut) = (&art.behind, (false, false));
    for len in [0.8, 2.0, 6.0] {
        for i in 0..=200 {
            let t = len * i as f32 / 200.0;
            let stay = lasts(b, len, shut);
            let part = leaving(&fading(stay), stay - t, 0.0);
            let ground = hidden(b, (t, len), shut);
            assert!(
                t < len / 2.0 || part < 0.05 || ground > 0.8,
                "{t} of {len}: {part} on {ground}"
            );
        }
        assert!(hidden(b, (0.0, len), shut) < 0.01);
        assert!(hidden(b, (len, len), shut) < 0.01);
    }
}

#[test]
fn a_chart_that_takes_its_time_is_not_pale_until_the_end() {
    let rows = json!([["a", 3], ["b", 2], ["c", 1]]);
    let chart = |come: Value, t: f32| {
        let mut part = json!({"kind": "chart", "w": 900, "h": 500, "chart": {"kind": "bars"}});
        if !come.is_null() {
            part["come"] = come;
        }
        whole(json!({"data": {"t": rows}, "parts": [part]}), t).quads
    };
    // A quarter of the way in both: the second one grows by itself and has nothing that fades.
    let slow = chart(json!({"how": "draw", "secs": 2.8}), 0.7);
    assert_eq!(slow, chart(Value::Null, 0.35));
}

#[test]
fn a_piece_of_a_flat_oval_is_as_flat_as_the_oval() {
    let part = |h: f32| json!([{"kind": "oval", "w": 200, "h": h, "part": 0.5, "fill": "accent"}]);
    let high = |h: f32| {
        let ink = drawn(part(h), 1.0);
        let glyph = ink.quads.last().unwrap();
        glyph.0.iter().flatten().copied().collect::<Vec<f32>>()
    };
    assert_ne!(high(200.0), high(60.0));
}

#[test]
fn a_scale_has_a_few_lines_however_far_it_goes() {
    let few = |rows: &Value, chart: Value| {
        let name = format!("{chart} {rows}");
        let chart = json!([{"kind": "chart", "w": 900, "h": 500, "chart": chart}]);
        let ink = whole(json!({"data": {"t": rows}, "parts": chart}), 3.0);
        assert!(ink.quads.len() < 600, "{name}: {}", ink.quads.len());
        let fine = |v: &f32| v.is_finite();
        let all = ink.quads.iter().flat_map(|q| q.0.iter().flatten());
        assert!(all.clone().all(fine), "{name}");
    };
    let (two, three) = (
        json!([["a", 1, 2], ["b", 2, 3]]),
        json!([["a", 1, 2, 4], ["b", 2, 3, 1]]),
    );
    for kind in [
        "dots", "lines", "area", "bars", "columns", "lollipop", "slope", "heat", "stacked", "race",
        "gauge",
    ] {
        let data = if kind == "dots" { &two } else { &three };
        for (least, most) in [(0.0, 1e6), (0.0, 1e9), (-1e9, 1e9), (1e9, 0.0)] {
            few(
                data,
                json!({"kind": kind, "grid": true, "least": least, "most": most}),
            );
        }
        let far = json!([["a", 1e9, 1e9], ["b", 1e9, 1e9]]);
        few(&far, json!({"kind": kind, "grid": true}));
    }
}

#[test]
fn each_copy_shows_the_picture_of_its_row() {
    let rows = |all: &[&str]| -> Value { all.iter().map(|a| json!({"asset": a})).collect() };
    let seen = |all: &[&str]| {
        let part = json!([{"kind": "picture", "asset": "row", "w": 90, "h": 60, "many": {"data": "p", "gap": 9}}]);
        whole(json!({"data": {"p": rows(all)}, "parts": part}), 3.0)
            .quads
            .len()
    };
    let one = seen(&["@photo-dune"]);
    assert!(one > 0);
    assert_eq!(seen(&["@photo-dune", "@photo-cup", "@photo-mara"]), 3 * one);
    assert_eq!(
        seen(&["@photo-dune", ""]),
        one,
        "a row without one stays empty"
    );
}

#[test]
fn a_drawing_in_a_drawing_is_the_same_one_smaller() {
    let own = json!({"parts": [{"kind": "box", "x": 100, "y": 50, "w": 400, "h": 200, "fill": "accent"}]});
    let inside = |more: Value| {
        let mut part =
            json!({"kind": "graphic", "x": 200, "y": 100, "w": 800, "h": 450, "art": own});
        let more = more.as_object().unwrap().clone();
        part.as_object_mut().unwrap().extend(more);
        drawn(json!([part]), 3.0).quads
    };
    let by_hand =
        json!([{"kind": "box", "x": 250, "y": 125, "w": 200, "h": 100, "fill": "accent"}]);
    // Its scale, its way and its box, as the place on the page.
    let place = |q: &Quad| {
        let ([a, _, _, d], [x, y, ..], b) = (q.0[0], q.0[1], q.0[2]);
        [b[0] * a + x, b[1] * d + y, b[2] * a + x, b[3] * d + y]
    };
    let (small, own) = (inside(json!({})), drawn(by_hand, 3.0).quads);
    assert_eq!(small.len(), own.len());
    assert_eq!(place(&small[0]), place(&own[0]));
    assert_eq!(small[0].0[9], own[0].0[9], "nothing cuts it");
    let late = json!({"come": {"how": "none", "at": 4}});
    assert!(inside(late).is_empty(), "it comes with its part");
}

#[test]
fn a_drawing_in_a_drawing_has_a_ground_only_where_it_says_so() {
    let quads = |own: Value| {
        let part = json!([{"kind": "graphic", "w": 800, "h": 450, "art": own}]);
        drawn(part, 3.0).quads.len()
    };
    let part = json!([{"kind": "box", "w": 90, "h": 90, "fill": "ink"}]);
    let bare = quads(json!({ "parts": part }));
    let lit = quads(json!({"parts": part, "behind": {"tone": "ground", "much": 1}}));
    assert!(lit > bare, "{lit} {bare}");
}

#[test]
fn a_drawing_without_colours_of_its_own_wears_those_around_it() {
    let quads = |around: &str, own: Value| {
        let part = json!([{"kind": "graphic", "w": 1600, "h": 900, "art": own}]);
        whole(json!({"style": around, "parts": part}), 3.0).quads
    };
    let own = json!({"parts": [{"kind": "box", "w": 90, "h": 90, "fill": "accent"}]});
    assert_ne!(quads("paper", own.clone()), quads("terminal", own.clone()));
    let mut styled = own;
    styled["style"] = json!("swiss");
    assert_eq!(quads("paper", styled.clone()), quads("terminal", styled));
}
