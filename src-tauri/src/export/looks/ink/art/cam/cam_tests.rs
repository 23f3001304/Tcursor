use super::*;
use crate::edit::art::{patched, Art};
use crate::export::looks::ink::pen::turn::put;
use serde_json::json;

const PAGE: [f32; 2] = [1920.0, 1080.0];

fn art(view: serde_json::Value) -> Art {
    let change = json!({"view": view, "parts": [
        {"id": "a", "kind": "box", "x": 100, "y": 100, "w": 200, "h": 100, "fill": "accent"},
        {"id": "b", "kind": "box", "x": "3000+t*100", "y": 100, "w": 200, "h": 100, "fill": "accent"},
    ]});
    patched(&Art::default(), &change).unwrap()
}

fn mid(art: &Art, t: f32, at: [f32; 2]) -> [f32; 2] {
    let l = Live::of(art, t, 20.0);
    let cam = Cam::of(&l, &Places::of(&l), PAGE).unwrap();
    put(&cam.on(0.0).unwrap().0, at)
}

#[test]
fn it_looks_at_what_it_is_told_and_goes_on_following_it() {
    let art = art(json!([{"to": "a"}, {"at": 1, "secs": 1, "to": "b"}]));
    let near = |p: [f32; 2]| p[0].abs() < 1.0 && p[1].abs() < 1.0;
    assert!(near(mid(&art, 0.5, [200.0, 150.0])));
    for t in [2.5, 6.0] {
        assert!(near(mid(&art, t, [3100.0 + t * 100.0, 150.0])), "{t}");
    }
}

#[test]
fn nothing_jumps_while_a_drift_is_left_in_the_middle_of_a_flight() {
    let art = art(json!([
        {"to": "a", "drift": 0.1},
        {"at": 1, "secs": 1.5, "on": [900, 300, 500, 300], "tip": 40, "drift": 0.1},
        {"at": 1.8, "secs": 1, "to": "b", "turn": 20},
    ]));
    let step = 1.0 / 240.0;
    let mut last = mid(&art, 0.0, [600.0, 300.0]);
    let mut pace = 0.0;
    for i in 1..1000 {
        let now = mid(&art, i as f32 * step, [600.0, 300.0]);
        let far = (now[0] - last[0]).hypot(now[1] - last[1]);
        assert!((far - pace).abs() < 12.0, "{i}: {pace} then {far}");
        (last, pace) = (now, far);
    }
}

#[test]
fn a_stop_at_something_that_is_not_there_is_refused() {
    let change = json!({"view": [{"to": "nobody"}]});
    let why = patched(&Art::default(), &change).unwrap_err();
    assert!(why.contains("nobody"), "{why}");
}
