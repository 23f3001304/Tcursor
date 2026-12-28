use crate::edit::art::{patched, Art, GRAPHIC};
use crate::edit::look::Look;
use crate::edit::object::Object;
use crate::export::gpu::stage::{nowhere, panel};
use crate::export::looks::ink::pen::Quad;
use crate::export::looks::plan::given::Given;
use crate::export::looks::plan::only::Known;
use crate::export::looks::plan::plan;
use crate::export::scene::Scene;
use crate::export::types::RectF;
use serde_json::{json, Value};

const MS: [u32; 3] = [1000, 3000, 6000];

fn films([a, b]: [Value; 2]) -> Vec<Look> {
    let of = |(id, art, from, to): (&str, Value, u32, u32)| {
        let mut k: Look = serde_json::from_value(json!({
            "id": id, "look": GRAPHIC, "start_ms": from, "end_ms": to
        }))
        .unwrap();
        k.art = Some(patched(&Art::default(), &art).unwrap().into());
        k
    };
    vec![of(("a", a, MS[0], MS[1])), of(("b", b, MS[1], MS[2]))]
}

// An object in the right half of the window, a quarter as wide and half as high.
fn known(id: &str) -> Known {
    Known {
        object: Object {
            id: id.into(),
            ..Object::default()
        },
        around: [0.5, 0.25, 0.25, 0.5],
    }
}

fn drawn(looks: &[Look], ms: u32) -> Vec<Quad> {
    let s = Scene {
        screen: panel(192.0, 108.0, 1536.0, 864.0, 1.0),
        camera: nowhere(),
        src: RectF {
            x: 0.0,
            y: 0.0,
            w: 1280.0,
            h: 720.0,
        },
    };
    let mut given = Given::new(&s, (1920, 1080), (1280, 720));
    given.known = ["o1", "o2"].map(known).into();
    let p = plan(&given.at(ms), looks, false).unwrap();
    let inks = p.steps.into_iter().filter_map(|s| s.ink);
    inks.flat_map(|i| i.quads).collect()
}

// The box of a quad on a page of 1920 x 1080 that is not turned: left, top, width and height.
fn on(q: &Quad) -> [f32; 4] {
    let ([a, _, _, d], [e, f, ..], [x0, y0, x1, y1]) = (q.0[0], q.0[1], q.0[2]);
    [a * x0 + e, d * y0 + f, a * (x1 - x0), d * (y1 - y0)]
}

fn there(q: &Quad) -> f32 {
    (q.0[6][0] / 4096.0).floor() / 4095.0
}

// Those that are there for more than a trace.
fn seen(looks: &[Look], ms: u32) -> Vec<Quad> {
    let mut all = drawn(looks, ms);
    all.retain(|q| there(q) > 0.02);
    all
}

fn close(a: [f32; 4], b: [f32; 4]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1.5)
}

fn sheet(parts: Value) -> Value {
    json!({"size": [1920, 1080], "fit": "cover", "parts": parts})
}

fn card(at: [u32; 4], more: Value) -> Value {
    let [x, y, w, h] = at;
    let mut p =
        json!({"id": "card", "kind": "box", "x": x, "y": y, "w": w, "h": h, "fill": "#ff0000"});
    let own = p.as_object_mut().unwrap();
    own.extend(more.as_object().unwrap().clone());
    p
}

fn way() -> Vec<Look> {
    films([
        sheet(json!([card([100, 100, 200, 100], json!({}))])),
        sheet(json!([card(
            [1000, 600, 600, 400],
            json!({"come": {"how": "carry", "secs": 1}})
        )])),
    ])
}

#[test]
fn a_card_goes_on_from_its_old_place_and_nothing_jumps_on_the_way() {
    let looks = way();
    let last = drawn(&looks, MS[1] - 10);
    assert_eq!(last.len(), 1, "it does not leave");
    assert!(close(on(&last[0]), [100.0, 100.0, 200.0, 100.0]));
    let first = drawn(&looks, MS[1]);
    assert!(first
        .iter()
        .all(|q| close(on(q), [100.0, 100.0, 200.0, 100.0])));
    let mut was = on(&first[0]);
    for ms in (MS[1]..MS[1] + 1100).step_by(16) {
        let now = on(&drawn(&looks, ms)[0]);
        for i in 0..4 {
            assert!(
                (now[i] - was[i]).abs() < 40.0 && now[i] > was[i] - 0.1,
                "{ms}: {was:?} {now:?}"
            );
        }
        was = now;
    }
    let there = drawn(&looks, MS[1] + 1100);
    assert_eq!(there.len(), 1, "nothing of the old one is left");
    assert!(close(on(&there[0]), [1000.0, 600.0, 600.0, 400.0]));
}

#[test]
fn what_the_next_one_does_not_take_leaves_as_ever() {
    let mut looks = way();
    let bare = sheet(json!([
        card([100, 100, 200, 100], json!({})),
        {"id": "other", "kind": "box", "x": 900, "y": 100, "w": 200, "h": 100, "fill": "#00ff00"}
    ]));
    looks[0].art = Some(patched(&Art::default(), &bare).unwrap().into());
    assert_eq!(drawn(&looks, 2000).len(), 2);
    let end = seen(&looks, MS[1] - 1);
    assert_eq!(end.len(), 1);
    assert!(close(on(&end[0]), [100.0, 100.0, 200.0, 100.0]));
}

#[test]
fn a_part_of_a_group_goes_on_and_the_rest_of_its_group_does_not() {
    let group = json!([{"id": "all", "kind": "group", "x": 50, "y": 50, "parts": [
        card([100, 100, 200, 100], json!({})),
        {"id": "other", "kind": "box", "x": 900, "y": 100, "w": 200, "h": 100, "fill": "#00ff00"}
    ]}]);
    let mut looks = way();
    looks[0].art = Some(patched(&Art::default(), &sheet(group)).unwrap().into());
    let place = [150.0, 150.0, 200.0, 100.0];
    let end = seen(&looks, MS[1] - 1);
    assert!(end.len() == 1 && close(on(&end[0]), place));
    assert!(close(on(&drawn(&looks, MS[1])[0]), place));
}

#[test]
fn one_becomes_many_and_many_become_one() {
    let dots = |n: u32, more: Value| {
        let mut p = card([200, 500, 50, 50], more);
        p["many"] = json!({"n": n, "lay": "across", "gap": 100});
        sheet(json!([p]))
    };
    let carry = || json!({"come": {"how": "carry", "secs": 1}});
    let split = films([dots(1, json!({})), dots(4, carry())]);
    let first = drawn(&split, MS[1]);
    assert!(first
        .iter()
        .all(|q| close(on(q), [200.0, 500.0, 50.0, 50.0])));
    let own = drawn(&split, MS[1] + 1200);
    assert_eq!(own.len(), 4);
    let gather = films([dots(4, json!({})), dots(1, carry())]);
    assert_eq!(drawn(&gather, MS[1] - 1).len(), 4);
    let at = |ms: u32| {
        let mut x: Vec<i32> = drawn(&gather, ms)
            .iter()
            .map(|q| (on(q)[0] / 10.0).round() as i32 * 10)
            .collect();
        x.sort_unstable();
        x.dedup();
        x
    };
    assert_eq!(at(MS[1]), [200, 350, 500, 650]);
    assert_eq!(at(MS[1] + 1200), [200]);
}

#[test]
fn a_card_grows_out_of_the_recorded_window_and_goes_back_into_it() {
    let way = json!({"how": "carry", "part": "@screen", "secs": 0.8});
    let own = json!({"kind": "picture", "asset": "@screen", "clip": true, "come": way, "go": way});
    let looks = films([
        sheet(json!([])),
        sheet(json!([card([100, 100, 200, 100], own)])),
    ]);
    let window = [192.0, 108.0, 1536.0, 864.0];
    for ms in [MS[1], MS[2] - 1] {
        let place = on(&drawn(&looks, ms)[0]);
        assert!(close(place, window), "{ms}: {place:?}");
    }
    assert!(close(
        on(&drawn(&looks, 4500)[0]),
        [100.0, 100.0, 200.0, 100.0]
    ));
}

#[test]
fn a_shadow_never_lies_on_the_part_it_belongs_to() {
    let own = |come: Value| {
        let mut more = json!({"shade": 0.8});
        if !come.is_null() {
            more["come"] = come;
        }
        sheet(json!([card([100, 100, 400, 200], more)]))
    };
    let looks = films([own(Value::Null), own(json!({"how": "carry", "secs": 1}))]);
    let soft = |q: &Quad| q.0[4][3] > 0.0;
    let last = drawn(&looks, MS[1] - 10);
    assert!(last.len() == 2 && soft(&last[0]) && !soft(&last[1]));
    for ms in (MS[1]..MS[1] + 1000).step_by(50) {
        let now = drawn(&looks, ms);
        assert!(soft(&now[0]) && !now[1..].iter().any(soft), "{ms}");
        assert!((there(&now[0]) - there(&last[0])).abs() < 0.01, "{ms}");
    }
}

#[test]
fn a_shadow_stays_as_long_as_the_card_that_turns_into_something_without_one() {
    let inside = json!({"parts": [{"kind": "box", "w": 100, "h": 100, "fill": "#0000ff"}]});
    let come = json!({"how": "carry", "secs": 1});
    let more = json!({"kind": "graphic", "art": inside, "come": come});
    let looks = films([
        sheet(json!([card([100, 100, 400, 200], json!({"shade": 0.8}))])),
        sheet(json!([card([900, 500, 400, 200], more)])),
    ]);
    let dark = |ms: u32| {
        let soft = drawn(&looks, ms).into_iter().filter(|q| q.0[4][3] > 0.0);
        soft.map(|q| there(&q)).sum::<f32>()
    };
    assert!((dark(MS[1]) - dark(MS[1] - 10)).abs() < 0.01 && dark(MS[1]) > 0.1);
    assert_eq!(dark(MS[1] + 1100), 0.0);
}

fn cut_out(only: &str, come: Value) -> Value {
    let own = json!({"kind": "picture", "asset": "@screen", "only": only});
    let mut p = card([600, 200, 300, 600], own);
    if !come.is_null() {
        p["come"] = come;
    }
    sheet(json!([p]))
}

#[test]
fn an_object_that_is_cut_out_of_the_window_comes_from_its_place_in_there() {
    let way = json!({"how": "carry", "part": "@screen", "secs": 0.8});
    let looks = films([sheet(json!([])), cut_out("o1", way)]);
    // It is a picture of the whole window with nothing else on it, so that lies exactly on the window.
    let first = &drawn(&looks, MS[1])[0];
    assert!(close(on(first), [192.0, 108.0, 1536.0, 864.0]));
    assert_eq!(there(first), 1.0);
}

#[test]
fn an_object_goes_on_as_itself_and_melts_into_another_one() {
    let carry = || json!({"how": "carry", "secs": 1});
    let own = films([cut_out("o1", Value::Null), cut_out("o1", carry())]);
    let first = seen(&own, MS[1]);
    assert!(first.iter().all(|q| there(q) == 1.0) && first.len() == 2);
    let other = films([cut_out("o1", Value::Null), cut_out("o2", carry())]);
    assert_eq!(seen(&other, MS[1]).len(), 1, "the new one is not there yet");
    let ways = (MS[1]..MS[1] + 1000).step_by(20).map(|ms| seen(&other, ms));
    let ways: Vec<Vec<f32>> = ways.map(|q| q.iter().map(there).collect()).collect();
    assert!(ways.iter().any(|w| w.len() == 2) && ways.iter().all(|w| w.iter().sum::<f32>() > 0.5));
    let done = seen(&other, MS[1] + 1100);
    assert!(done.len() == 1 && there(&done[0]) == 1.0);
}

#[test]
fn what_goes_back_into_the_window_is_there_all_the_way_and_the_rest_leaves_before() {
    let way = json!({"how": "carry", "part": "@screen", "secs": 1});
    let own = json!({"kind": "picture", "asset": "@screen", "clip": true, "go": way});
    let home = card([100, 100, 200, 100], own);
    let other = json!({"id": "other", "kind": "box", "x": 900, "y": 100, "w": 200, "h": 100, "fill": "#00ff00"});
    let group = json!({"id": "all", "kind": "group", "parts": [home, other]});
    for parts in [json!([home, other]), json!([group])] {
        let mut own = sheet(parts);
        own["behind"] = json!({"tone": "ground", "much": 1});
        let bare = |own: &Value| {
            let mut own = own.clone();
            own["parts"] = json!([]);
            seen(&films([sheet(json!([])), own]), 5000).len()
        };
        let ground = bare(&own);
        let looks = films([sheet(json!([])), own]);
        assert_eq!(seen(&looks, 4500).len(), ground + 2);
        for ms in (5300..MS[2]).step_by(20) {
            let all = seen(&looks, ms);
            let left = all.last().unwrap();
            assert!(there(left) > 0.99, "{ms}: {}", there(left));
            assert!(ms < 5400 || all.len() <= ground + 1, "{ms}: {}", all.len());
        }
    }
}

#[test]
fn without_a_drawing_before_it_fades_in_where_it_stands() {
    let looks = way();
    let alone = &looks[1..];
    assert!(drawn(alone, MS[1]).is_empty());
    let half = drawn(alone, MS[1] + 500);
    assert!(close(on(&half[0]), [1000.0, 600.0, 600.0, 400.0]));
}
