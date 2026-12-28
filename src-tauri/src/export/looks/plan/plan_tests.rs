use super::given::{Given, ALL_MS};
use super::*;
use crate::export::gpu::stage::{nowhere, panel};
use crate::export::looks::catalog::{catalog, entry};
use crate::export::scene::Scene;
use crate::export::types::RectF;

fn scene(w: f32, h: f32) -> Scene {
    Scene {
        screen: panel(w * 0.1, h * 0.1, w * 0.8, h * 0.8, 1.0),
        camera: nowhere(),
        src: RectF {
            x: 0.0,
            y: 0.0,
            w: 1280.0,
            h: 720.0,
        },
    }
}

fn looks(keys: &[&str]) -> Vec<Look> {
    keys.iter().map(|k| Given::look(k, 1000, 6000)).collect()
}

fn steps(keys: &[&str], webcam: bool, before: bool) -> Vec<Draw> {
    let s = scene(1920.0, 1080.0);
    let mut given = Given::new(&s, (1920, 1080), (1280, 720));
    given.webcam = webcam;
    let made = plan(&given.at(3000), &looks(keys), before);
    made.map_or(Vec::new(), |p| p.steps.iter().map(|s| s.draw).collect())
}

fn fx(d: &Draw) -> &'static str {
    match d {
        Draw::Fx { fx, .. } => fx,
        _ => "",
    }
}

#[test]
fn a_video_without_a_look_needs_no_pass_at_all() {
    assert!(steps(&[], true, false).is_empty());
    let s = scene(1920.0, 1080.0);
    let given = Given::new(&s, (1920, 1080), (1280, 720));
    assert!(plan(&given.at(8000), &looks(&["tilt", "sunlight"]), false).is_none());
}

#[test]
fn light_falls_on_the_webcam_and_a_tilt_does_not_move_it() {
    let all = steps(&["tilt", "sunlight"], true, false);
    let at = |f: &dyn Fn(&Draw) -> bool| all.iter().position(f).unwrap();
    let (window, webcam) = (at(&|d| *d == Draw::Scene), at(&|d| *d == Draw::Camera));
    let sun = at(&|d| fx(d) == "sunlight");
    assert!(window < webcam && webcam < sun, "{all:?}");
}

fn drawing(parts: serde_json::Value) -> Look {
    let mut look = Given::look("graphic", 1000, 6000);
    let change = serde_json::json!({ "parts": parts });
    let art = crate::edit::art::patched(&Default::default(), &change).unwrap();
    look.art = Some(Box::new(art));
    look
}

fn films(assets: &[&str], webcam: bool, before: bool) -> Option<Plan> {
    let parts: Vec<_> = assets
        .iter()
        .map(|a| serde_json::json!({"kind": "picture", "asset": a}))
        .collect();
    let s = scene(1920.0, 1080.0);
    let mut given = Given::new(&s, (1920, 1080), (1280, 720));
    given.webcam = webcam;
    plan(&given.at(3000), &[drawing(parts.into())], before)
}

#[test]
fn a_drawing_brings_the_pictures_of_the_recording_that_it_shows() {
    let p = films(&["@screen", "@cam", "@2.5", "@7", "@2.5"], true, false).unwrap();
    assert!(p.window && p.face);
    assert_eq!(p.stills, [2500, 7000]);
    let p = films(&["@cam"], false, false).unwrap();
    assert!(!p.face, "there is no webcam");
    let p = films(&[], true, false).unwrap();
    assert!(!p.window && !p.face && p.stills.is_empty());
    let left = films(&["@screen", "@cam"], true, true).unwrap();
    assert!(!left.face, "what a change-over leaves has no drawings");
}

#[test]
fn what_a_change_over_leaves_has_no_change_over_light_or_words_in_it() {
    let cut = &catalog()
        .looks
        .iter()
        .find(|e| e.place == Place::Cut)
        .unwrap()
        .key;
    let all = steps(&["tilt", cut, "sunlight", "thick-letters"], true, true);
    assert_eq!(all[0], Draw::Scene);
    assert!(all
        .iter()
        .all(|d| *d != Draw::Camera && fx(d) != "sunlight"));
    assert!(
        !steps(&[], false, true).is_empty(),
        "it is needed without looks too"
    );
}

#[test]
fn every_look_has_sound_numbers_at_every_moment_and_in_every_shape() {
    let shapes = [(1920, 1080), (1080, 1920), (1080, 1080), (642, 360)];
    let mut bad = Vec::new();
    for e in &catalog().looks {
        for (w, h) in shapes {
            let s = scene(w as f32, h as f32);
            let mut given = Given::new(&s, (w, h), (1280, 720));
            given.cam.scale = 1.8;
            let look = [Given::look(&e.key, 1000, 1000 + (e.secs * 1000.0) as u32)];
            for ms in (1000..look[0].end_ms)
                .step_by(97)
                .chain([look[0].end_ms - 1])
            {
                let p = plan(&given.at(ms), &look, false);
                let all = p.iter().flat_map(|p| &p.steps);
                if !all
                    .flat_map(|s| s.u.0.iter().flatten())
                    .all(|v| v.is_finite())
                {
                    bad.push(format!("{} at {ms} in {w}x{h}", e.key));
                    break;
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn a_look_for_the_whole_video_is_on_from_the_first_frame_to_the_last() {
    let s = scene(1920.0, 1080.0);
    let given = Given::new(&s, (1920, 1080), (1280, 720));
    for e in catalog().looks.iter().filter(|e| e.whole) {
        let mut look = Given::look(&e.key, 0, 0);
        look.whole = true;
        for ms in [0, 5000, ALL_MS - 1] {
            assert!(
                plan(&given.at(ms), &[look.clone()], false).is_some(),
                "{} at {ms}",
                e.key
            );
        }
    }
}

#[test]
fn a_hidden_window_keeps_only_what_does_not_need_it() {
    let mut s = scene(1920.0, 1080.0);
    s.screen.alpha = 0.0;
    let given = Given::new(&s, (1920, 1080), (1280, 720));
    assert!(plan(&given.at(3000), &looks(&["tilt", "circle"]), false).is_none());
    let p = plan(
        &given.at(3000),
        &looks(&["tilt", "circle", "sunlight"]),
        false,
    )
    .unwrap();
    let all: Vec<&str> = p.steps.iter().map(|s| fx(&s.draw)).collect();
    assert_eq!(all, ["sunlight"]);
    assert_eq!(entry("sunlight").unwrap().place, Place::Light);
}
