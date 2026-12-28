use super::*;
use crate::edit::art::{patched, Art};
use serde_json::json;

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
