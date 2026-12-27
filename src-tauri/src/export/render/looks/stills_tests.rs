use super::*;
use crate::export::preview::take_tests::take;

fn stills(name: &str) -> Option<(Stills, crate::session::paths::ProjectPaths)> {
    let paths = take(name, "16+T*200", 1000)?;
    let mut s = Stills::default();
    s.film = Film {
        path: paths.video(),
        crop: None,
        dims: (320, 180),
    };
    Some((s, paths))
}

fn mask() -> EffectRegion {
    serde_json::from_value(serde_json::json!({
        "id": "e0", "kind": "pixelate", "start_ms": 0, "end_ms": 1000,
        "fade_in_ms": 0, "fade_out_ms": 0, "rect": [0.0, 0.0, 1.0, 1.0], "strength": 1.0
    }))
    .unwrap()
}

#[test]
fn a_still_is_the_recording_at_that_moment_and_is_decoded_once() {
    let Some((mut s, paths)) = stills("stills") else {
        return;
    };
    let (a, b) = (s.at(200).unwrap(), s.at(800).unwrap());
    assert!(b.px[0] > a.px[0] + 80, "{} then {}", a.px[0], b.px[0]);
    std::fs::remove_dir_all(&paths.folder).ok();
    let again = s.at(200).unwrap();
    assert!(Arc::ptr_eq(&a.px, &again.px));
    assert_eq!(a.key, again.key);
    s.changed(1);
    assert_ne!(
        s.at(200).unwrap().key,
        a.key,
        "the card has to fetch it anew"
    );
    assert!(
        s.at(400).is_none(),
        "the recording is gone and this one was never seen"
    );
}

#[test]
fn what_is_hidden_in_the_video_is_hidden_in_its_stills() {
    let grain = "if(eq(mod(X+Y,2),0),16,235)";
    let Some(paths) = take("stills_hidden", grain, 1000) else {
        return;
    };
    let mut s = Stills::default();
    s.film = Film {
        path: paths.video(),
        crop: None,
        dims: (320, 180),
    };
    let contrast = |s: &mut Stills| {
        let px = s.at(300).unwrap().px;
        px[320 * 90 + 100].abs_diff(px[320 * 90 + 101])
    };
    assert!(contrast(&mut s) > 150);
    s.masks = vec![mask()];
    s.changed(1);
    assert!(contrast(&mut s) < 20);
    std::fs::remove_dir_all(&paths.folder).ok();
}
