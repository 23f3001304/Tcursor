use super::live::come::leaving;
use super::live::Live;
use super::part::sheet;
use super::{fading, hidden, lasts};
use crate::edit::art::{patched, Art};
use crate::export::looks::ink::pen::{Ink, Page, Pen};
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
    sheet(&mut pen, &l, None, None, &Default::default());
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
