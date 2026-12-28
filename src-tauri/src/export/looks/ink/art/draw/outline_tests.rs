use super::*;
use crate::edit::art::{patched, Art};
use serde_json::json;

#[test]
fn an_oval_turns_into_a_box_by_its_corners() {
    let far = |round: f32| {
        let line = &squared([100.0, 100.0, 300.0, 200.0], round, 0.2)[0];
        let off = line
            .iter()
            .map(|q| [(q[0] - 250.0) / 150.0, (q[1] - 200.0) / 100.0]);
        let off: Vec<_> = off.collect();
        assert!(off.iter().flatten().all(|v| v.abs() < 1.001));
        off.iter()
            .map(|q| q[0].hypot(q[1]))
            .fold([9.0f32, 0.0], |a, v| [a[0].min(v), a[1].max(v)])
    };
    let [least, most] = far(100.0);
    assert!((least - 1.0).abs() < 1e-3 && (most - 1.0).abs() < 1e-3);
    assert!(
        far(50.0)[1] > 1.15 && far(50.0)[1] < 1.25,
        "{:?}",
        far(50.0)
    );
    assert!((far(0.0)[1] - 2f32.sqrt()).abs() < 1e-3, "{:?}", far(0.0));
}

#[test]
fn a_small_drawing_made_large_stays_round() {
    // A circle that is 20 units wide in its own drawing and 2000 on the sheet.
    let d = "M0 10A10 10 0 0 1 20 10A10 10 0 0 1 0 10Z";
    let part = json!({"id": "ring", "kind": "path", "d": d, "x": 0, "y": 0, "w": 2000, "h": 2000});
    let art = patched(&Art::default(), &json!({ "parts": [part] })).unwrap();
    let l = Live::of(&art, 1.0, 4.0);
    let line = &outline(&art.parts[0], &l, &Places::default(), 0.2)[0];
    let off = line.windows(2).map(|w| {
        let mid = [0, 1].map(|i| (w[0][i] + w[1][i]) / 2.0 - 1000.0);
        (1000.0 - mid[0].hypot(mid[1])).abs()
    });
    let most = off.fold(0.0, f32::max);
    assert!(most < 0.8, "{most}");
}
