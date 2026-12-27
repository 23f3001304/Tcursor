use super::given::Given;
use super::numbers::row;
use super::*;
use crate::edit::art::GRAPHIC;
use crate::edit::made::recipes::ready as all_ready;
use crate::edit::stand::Stand;
use crate::edit::words::{Words, FREE_TEXT};
use crate::export::gpu::stage::{nowhere, panel};
use crate::export::looks::catalog::{catalog, Place};
use crate::export::scene::Scene;
use crate::export::types::RectF;

const OUT: [f32; 2] = [1920.0, 1080.0];

// The passes that hold words, at a quiet moment of the look.
fn with_words(look: Look) -> Vec<Step> {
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
    let given = Given::new(&s, (1920, 1080), (1280, 720));
    let mid = (look.start_ms + look.end_ms) / 2;
    let p = plan(&given.at(mid), &[look], false).unwrap();
    p.steps.into_iter().filter(|s| s.ink.is_some()).collect()
}

fn ready(change: impl Fn(&mut Words)) -> Vec<(String, Vec<Step>)> {
    let all = all_ready().all.iter().filter(|r| r.made.on_words());
    all.map(|r| {
        let mut words = r.words.clone().unwrap_or_default();
        words.text = "Room".into();
        change(&mut words);
        let mut k = Given::look(FREE_TEXT, 1000, 6000);
        k.words = Some(Box::new(words));
        k.made = Some(Box::new(r.made.clone()));
        (r.key.clone(), with_words(k))
    })
    .collect()
}

// Where the letters of a pass are drawn: the middle of the first of them, in pixels.
fn letter(s: &Step) -> [f32; 2] {
    let q = &s.ink.as_ref().unwrap().quads[0].0;
    let k = OUT[1] / 1080.0;
    let [a, b, c, d] = q[0];
    let [x, y] = [(q[2][0] + q[2][2]) / 2.0, (q[2][1] + q[2][3]) / 2.0];
    [(a * x + c * y + q[1][0]) * k, (b * x + d * y + q[1][1]) * k]
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.6
}

#[test]
fn a_text_takes_all_that_its_effect_draws_along() {
    let mid = ready(|w| w.spot.at = [0.5, 0.5]);
    let moved = ready(|w| w.spot.at = [0.7, 0.3]);
    assert!(mid.len() > 10);
    for ((key, a), (_, b)) in mid.iter().zip(&moved) {
        assert!(!a.is_empty() && a.len() == b.len(), "{key}");
        for (a, b) in a.iter().zip(b) {
            let (from, to) = (letter(a), letter(b));
            let cam = |s: &Step, i: usize| s.u.0[row::CAM][1 + i];
            for (i, way) in [0.2 * OUT[0], -0.2 * OUT[1]].into_iter().enumerate() {
                let by = to[i] - from[i] + cam(b, i) - cam(a, i);
                assert!(close(by, way), "{key}: {by} instead of {way}");
            }
        }
    }
}

#[test]
fn a_turned_text_is_not_cut_off_on_its_way_to_an_effect() {
    let turned = ready(|w| {
        w.spot.at = [0.5, 0.5];
        w.spot.turn = 90.0;
        w.face.size = 0.3;
    });
    for (key, steps) in turned {
        for s in steps.iter().filter(|s| matches!(s.draw, Draw::Mesh { .. })) {
            let [x, y] = letter(s);
            assert!((0.0..OUT[0]).contains(&x), "{key}");
            assert!((y - OUT[1] / 2.0).abs() < 0.2 * OUT[1], "{key}: {y}");
        }
    }
}

#[test]
fn opacity_and_brightness_reach_every_pass_with_words() {
    let faint = ready(|w| {
        w.ink.alpha = 0.4;
        w.ink.light = 1.5;
    });
    for (key, steps) in faint {
        let bright = |s: &Step| (s.u.0[row::CUR2][1] - 0.5).abs() < 1e-5;
        assert!(steps.iter().any(bright), "{key}");
        for s in steps {
            let u = &s.u.0;
            assert!((u[row::CUR][2] - 0.6).abs() < 1e-5, "{key}");
            assert!(bright(&s) || u[row::CUR2][1] == 0.0, "{key}");
        }
    }
}

#[test]
fn a_ready_made_text_can_be_moved_turned_and_faded() {
    let own = catalog().looks.iter();
    let own =
        own.filter(|e| e.place == Place::Words && ![FREE_TEXT, GRAPHIC].contains(&e.key.as_str()));
    for e in own.filter(|e| e.needs.is_empty()) {
        let at = |stand: Stand| {
            let mut k = Given::look(&e.key, 1000, 1000 + (e.secs * 1000.0) as u32);
            k.stand = stand;
            with_words(k)
        };
        let usual = at(Stand::default());
        let by = [0.1, -0.05];
        let moved = at(Stand {
            at: by,
            alpha: 0.5,
            ..Stand::default()
        });
        assert!(!usual.is_empty(), "{}", e.key);
        for (a, b) in usual.iter().zip(&moved) {
            assert!((b.u.0[row::CUR][2] - 0.5).abs() < 1e-5, "{}", e.key);
            // Solid letters stand in space, so their sheet stays and the shape moves.
            let pose = |s: &Step, i: usize| s.u.0[row::POSE + i][3];
            let last = |s: &Step| s.ink.as_ref().unwrap().quads.len() - 1;
            let on = |s: &Step| {
                let q = &s.ink.as_ref().unwrap().quads[last(s)].0;
                [q[1][0], q[1][1]]
            };
            let (p, q) = (on(a), on(b));
            for i in 0..2 {
                let way = by[i] * OUT[i];
                let got = q[i] - p[i] + pose(b, i) - pose(a, i);
                assert!((got - way).abs() < 0.03 * OUT[i], "{}: {got} {way}", e.key);
            }
        }
    }
}

#[test]
fn the_sliders_begin_at_what_a_look_does_to_the_picture_behind_it() {
    let words = catalog().looks.iter();
    let words = words.filter(|e| e.place == Place::Words && e.key != FREE_TEXT);
    let mut wrong = Vec::new();
    for e in words {
        let k = Given::look(&e.key, 1000, 1000 + (e.secs * 1000.0) as u32);
        let u = &with_words(k)[0].u.0;
        let dark = u[row::KNOB][3] / told::DARKEST;
        let soft = u[row::RECT2][2] / OUT[1] / told::SOFTEST;
        let said = e.behind.unwrap_or_default();
        let near = |a: f32, b: f32| (a.min(1.0) - b).abs() < 0.03;
        if !near(dark, said.dark) || !near(soft, said.soft) {
            wrong.push(format!("{}: {dark:.2} {soft:.2}", e.key));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_picture_behind_does_what_the_user_wants() {
    let mut k = Given::look("word-by-word", 1000, 6000);
    let dark = |k: &Look| with_words(k.clone())[0].u.0[row::KNOB][3];
    assert!(dark(&k) > 0.5);
    k.stand.dark = Some(0.0);
    assert_eq!(dark(&k), 0.0);
    k.stand.dark = Some(1.0);
    assert!(dark(&k) > 0.8);
}
