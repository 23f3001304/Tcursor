use super::*;
use crate::edit::made::patched;
use serde_json::json;

fn back(past: f32) -> Made {
    let part = json!({ "pixels": { "ago": "0.1" } });
    let m = json!({ "past": past, "parts": [part] });
    patched(&Made::default(), &m).unwrap()
}

#[test]
fn only_an_effect_that_looks_back_keeps_pictures() {
    assert_eq!(gap(&back(0.6)), Some(0.05));
    assert_eq!(gap(&back(0.0)), None);
    assert_eq!(gap(&back(0.05)), Some(LEAST));
    let still = json!({ "past": 1, "parts": [{ "pixels": { "gain": "1.2" } }] });
    assert_eq!(gap(&patched(&Made::default(), &still).unwrap()), None);
    let asks = json!({ "past": 1.2, "parts": [{ "pixels": { "gain": "past_lum(x, y, 0.2)" } }] });
    assert_eq!(gap(&patched(&Made::default(), &asks).unwrap()), Some(0.1));
}

// A still of the preview draws these frames first, so they have to be the ones the export kept.
#[test]
fn a_still_finds_the_frames_the_export_has_kept() {
    let kept = |start: u32, to: u32, fps: u64, m: &Made| {
        let gap = gap(m).unwrap();
        let (mut held, mut out) = (None, Vec::new());
        for j in 0..to as usize {
            let ms = (j as u64 * 1000 / fps) as u32;
            if ms < start || j as u64 >= to as u64 * fps / 1000 {
                continue;
            }
            let n = number((ms - start) as f32 / 1000.0, gap);
            if held != Some(n) {
                held = Some(n);
                out.push((n, j));
            }
        }
        out
    };
    for (past, start) in [
        (0.5, 0),
        (0.6, 1234),
        (0.3, 90_017),
        (2.0, 400),
        (0.05, 700),
    ] {
        let m = back(past);
        for after in [0, 40, 333, 1000, 2500] {
            let out_ms = start + after;
            let all = frames(&m, start, out_ms, 60);
            assert!(all.len() < KEPT, "{past} {after}: {all:?}");
            let own = kept(start, out_ms, 60, &m);
            let from = number((after as f32 / 1000.0 - past).max(0.0), gap(&m).unwrap());
            let own: Vec<usize> = own.iter().filter(|k| k.0 >= from).map(|k| k.1).collect();
            let missing: Vec<_> = own.iter().filter(|j| !all.contains(j)).collect();
            assert!(
                missing.is_empty(),
                "{past} {start} {after}: {own:?} and {all:?}"
            );
        }
    }
}
