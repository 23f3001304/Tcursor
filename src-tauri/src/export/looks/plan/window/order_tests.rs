use super::*;
use crate::edit::look::Look;
use crate::export::gpu::stage::{nowhere, panel};
use crate::export::looks::catalog::catalog;
use crate::export::looks::plan::given::Given;
use crate::export::looks::plan::numbers::row;
use crate::export::looks::plan::window::cast::weights;
use crate::export::looks::plan::{plan, Plan, Step};
use crate::export::looks::story::gear;
use crate::export::scene::Scene;
use crate::export::types::RectF;

fn scene() -> Scene {
    Scene {
        screen: panel(192.0, 108.0, 1536.0, 864.0, 1.0),
        camera: nowhere(),
        src: RectF {
            x: 0.0,
            y: 0.0,
            w: 1280.0,
            h: 720.0,
        },
    }
}

// Each one starts and ends a little later than the one before.
fn stacked(keys: &[&str]) -> Vec<Look> {
    let look = |(i, key): (usize, &&str)| {
        let from = i as u32 * 400;
        let mut l = Given::look(key, 1000 + from, 6000 + from);
        (l.id, l.layer) = (format!("look{i}"), i as u32);
        l
    };
    keys.iter().enumerate().map(look).collect()
}

fn at(keys: &[&str], ms: u32) -> Option<Plan> {
    let s = scene();
    let mut given = Given::new(&s, (1920, 1080), (1280, 720));
    given.webcam = true;
    plan(&given.at(ms), &stacked(keys), false)
}

// How often the pointer is on the finished picture, followed from pass to pass.
fn pointers(p: &Plan) -> f32 {
    let (mut window, mut last, mut under, mut aside) = (0.0, 0.0, 0.0, 0.0);
    for s in &p.steps {
        let u = &s.u.0;
        let pen = s.pen as u8 as f32;
        match s.draw {
            Draw::Hand => window += pen,
            Draw::Keep | Draw::Camera => {}
            Draw::Aside { .. } => aside = last,
            // It has to be on both pictures, or it is cut off at the edge of the object.
            Draw::Only { .. } if (aside - 1.0_f32).abs() > 1e-3 => return aside,
            Draw::Only { .. } => {}
            _ if s.inner => assert_eq!(pen, 0.0),
            Draw::Scene => {
                let bare = u[row::PICS][2] > 0.5;
                (under, last) = (last, if bare { 0.0 } else { window });
            }
            Draw::Mesh { .. } => last += if s.two { 0.0 } else { window + pen },
            Draw::Join => {
                let k = u[row::FLIP][3];
                last = (under + pen) * (1.0 - k) + last * k;
            }
            Draw::Fx { .. } => last += pen,
        }
    }
    last
}

fn once(keys: &[&str], bad: &mut Vec<String>) {
    for ms in [1000, 1390, 1400, 1450, 1900, 3000, 5990, 6200] {
        let Some(p) = at(keys, ms) else { continue };
        if !p.hand {
            continue;
        }
        let n = pointers(&p);
        if (n - 1.0).abs() > 1e-3 {
            bad.push(format!("{keys:?} at {ms}: {n}"));
        }
    }
}

fn on_clip() -> Vec<&'static str> {
    let of = |p: Place| !matches!(p, Place::Cut | Place::Light | Place::Words);
    let all = catalog().looks.iter().filter(|e| of(e.place));
    all.map(|e| e.key.as_str()).collect()
}

fn shapes() -> Vec<&'static str> {
    let shape = |k: &&str| gear(k).is_some_and(|g| !g.mesh.is_empty());
    on_clip().into_iter().filter(shape).collect()
}

#[test]
fn the_pointer_is_painted_once_whatever_two_are_combined() {
    let mut bad = Vec::new();
    let all = on_clip();
    for a in &all {
        once(&[a], &mut bad);
        for b in &all {
            once(&[a, b], &mut bad);
        }
    }
    assert!(
        bad.is_empty(),
        "{} are wrong: {:#?}",
        bad.len(),
        &bad[..9.min(bad.len())]
    );
}

#[test]
fn a_pointer_that_has_faded_out_is_not_drawn_on_top_again() {
    for keys in [&["lift"][..], &["tilt", "lift"], &["lift", "tilt"]] {
        let p = at(keys, 3400).unwrap();
        let pens = p.steps.iter().filter(|s| s.pen);
        let strong = pens.map(|s| s.u.0[row::CUR][3]).fold(0.0, f32::max);
        assert!(strong < 0.01, "{keys:?}: {strong}");
        assert!(p.hand, "{keys:?}");
    }
}

#[test]
fn the_pointer_is_painted_once_with_three_and_in_every_mix() {
    let mut bad = Vec::new();
    for m in &catalog().mixes {
        let keys: Vec<&str> = m.parts.iter().map(|p| p.look.as_str()).collect();
        once(&keys, &mut bad);
    }
    let shapes = shapes();
    for (i, a) in shapes.iter().enumerate() {
        let next = |n: usize| shapes[(i + n) % shapes.len()];
        for keys in [
            [a, next(1), next(3)],
            [a, "tilt", next(2)],
            [a, "close-up", "water"],
            ["tilt", "close-up", a],
        ] {
            once(&keys, &mut bad);
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn every_pair_of_shapes_has_sound_numbers() {
    let mut bad = Vec::new();
    for a in shapes() {
        for b in shapes()
            .into_iter()
            .chain(["tilt", "close-up", "colour-pop"])
        {
            for ms in [1000, 1400, 1401, 2500, 5999, 6399] {
                let p = at(&[a, b], ms);
                let mut all = p.iter().flat_map(|p| &p.steps);
                if !all.all(|s| s.u.0.iter().flatten().all(|v| v.is_finite())) {
                    bad.push(format!("{a} and {b} at {ms}"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn the_lower_of_two_shapes_is_drawn_into_the_window_of_the_higher_one() {
    let p = at(&["cloth", "box"], 3000).unwrap();
    let kept = p.steps.iter().position(|s| s.draw == Draw::Keep).unwrap();
    let mesh = |s: &Step| match s.draw {
        Draw::Mesh { mesh, .. } => mesh,
        _ => "",
    };
    let shapes: Vec<_> = p.steps.iter().map(|s| (mesh(s), s.inner)).collect();
    assert_eq!(shapes[kept - 1], ("cloth", true));
    assert!(shapes[kept..].contains(&("box", false)), "{shapes:?}");
    assert_eq!(p.steps[0].draw, Draw::Hand);
}

#[test]
fn what_a_click_does_to_the_window_happens_inside_the_shape() {
    let p = at(&["blocks", "box"], 2200).unwrap();
    let q = at(&["box", "blocks"], 2200).unwrap();
    let order = |p: &Plan| p.steps.iter().map(|s| s.draw).collect::<Vec<_>>();
    assert_eq!(order(&p), order(&q));
}

#[test]
fn one_shape_alone_needs_no_picture_of_its_own() {
    for key in shapes() {
        let p = at(&[key], 3500).unwrap();
        let own = |s: &Step| s.inner || matches!(s.draw, Draw::Hand | Draw::Keep);
        assert!(!p.steps.iter().any(own), "{key}");
    }
}

#[test]
fn an_inner_shape_says_less_about_the_window_the_more_the_outer_one_takes_over() {
    assert_eq!(weights(&[1.0]), [1.0]);
    assert_eq!(weights(&[1.0, 0.25]), [0.75, 1.0]);
    assert_eq!(weights(&[0.5, 1.0, 0.5]), [0.0, 0.5, 1.0]);
    assert!(weights(&[]).is_empty());
}

#[test]
fn looks_of_one_key_that_darken_what_lies_around_them_do_it_once() {
    let p = at(&["neon", "circle", "neon"], 3000).unwrap();
    let share = |s: &Step| match s.draw {
        Draw::Fx { fx: "neon", .. } => Some(s.u.0[row::SIZE][3]),
        _ => None,
    };
    assert_eq!(
        p.steps.iter().filter_map(share).collect::<Vec<_>>(),
        [2.0, 0.0]
    );
    let p = at(&["soft-focus", "soft-focus"], 3000).unwrap();
    let one = |s: &&Step| {
        matches!(
            s.draw,
            Draw::Fx {
                fx: "soft-focus",
                ..
            }
        )
    };
    assert_eq!(p.steps.iter().filter(one).count(), 1);
}

#[test]
fn two_word_effects_blur_and_darken_the_picture_once() {
    let p = at(&["title", "key-points"], 3000).unwrap();
    let hazes = p
        .steps
        .iter()
        .filter(|s| s.u.0[row::RECT2][2] > 0.0 || s.u.0[row::KNOB][3] > 0.0);
    let hazes: Vec<_> = hazes.collect();
    assert!(hazes.len() <= 1 && hazes.iter().all(|s| s.ink.is_none()));
}

#[test]
fn the_same_stills_are_kept_once_and_every_look_finds_its_own() {
    let s = scene();
    let given = Given::new(&s, (1920, 1080), (1280, 720));
    let mut looks = stacked(&["box", "carousel", "globe"]);
    looks[0].stills = vec![100, 200];
    looks[1].stills = vec![300, 400, 500];
    looks[2].stills = vec![300, 400, 500];
    let p = plan(&given.at(3000), &looks, false).unwrap();
    assert_eq!(p.stills, [100, 200, 300, 400, 500]);
    let own = p.steps.iter().filter_map(|s| match s.draw {
        Draw::Mesh { mesh, .. } => Some((mesh, s.u.0[row::PICS][0], s.u.0[row::WIN][3])),
        _ => None,
    });
    let own: Vec<_> = own.collect();
    assert!(own.contains(&("box", 2.0, 0.0)), "{own:?}");
    assert!(own.contains(&("globe", 3.0, 2.0)), "{own:?}");
}

// A flat ground covers the recording, and the pointer with it.
#[test]
fn the_pointer_lies_under_a_flat_ground() {
    use crate::edit::words::{patched, Words, FREE_TEXT};
    let of = |ground: serde_json::Value| {
        let v = serde_json::json!({"text": "Hello", "behind": {"tone": ground}});
        let mut look = Given::look(FREE_TEXT, 1000, 6000);
        look.words = Some(Box::new(patched(&Words::default(), &v).unwrap()));
        let s = scene();
        let given = Given::new(&s, (1920, 1080), (1280, 720));
        plan(&given.at(3000), &[look], false).unwrap()
    };
    let covered = of("#f3eee4".into());
    let pen = |s: &Step| s.u.0[row::CUR][3] > 0.0;
    let painted = covered.steps.iter().position(pen).unwrap();
    assert!(painted + 1 < covered.steps.len(), "before the letters");
    assert_eq!(pointers(&covered), 1.0);
}
