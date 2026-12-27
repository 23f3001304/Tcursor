use super::super::scene::Scene;
use super::super::shapes::*;
use super::super::tests::{mixed, pixel, scene, skin, thing};
use super::super::{Eye, Ground, Lamp, Mesh, Place, Skin};
use super::picture;
use std::sync::Arc;

#[test]
fn the_picture_is_the_same_each_time_and_with_any_number_of_threads() {
    let s = mixed();
    let whole = picture(&s, 150, 110);
    assert!(whole == picture(&s, 150, 110));
    for n in [1, 3] {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(n)
            .build()
            .unwrap();
        assert!(
            whole == pool.install(|| picture(&s, 150, 110)),
            "{n} threads"
        );
    }
}

#[test]
fn the_nearer_body_hides_the_other_one_in_any_order() {
    let (a, b) = (
        thing(ball(0.2), [0.0, 0.0, 0.5], skin(0xff0000, 0.7)),
        thing(ball(0.3), [0.0; 3], skin(0x0000ff, 0.7)),
    );
    let one = picture(&scene(vec![a.clone(), b.clone()]), 64, 64);
    assert!(pixel(&one, 64, 32, 32)[0] > 150);
    assert!(one == picture(&scene(vec![b, a]), 64, 64));
}

#[test]
fn a_body_around_the_eye_is_cut_and_not_turned_inside_out() {
    let mut s = scene(vec![thing(
        cube([1.0, 0.1, 30.0], 0.0),
        [0.0, -0.4, 0.0],
        skin(0x2f6bff, 0.7),
    )]);
    s.eye.near = 1.0;
    let p = picture(&s, 100, 100);
    assert!((0..100).all(|x| pixel(&p, 100, x, 97)[3] == 255 && pixel(&p, 100, x, 2)[3] == 0));
}

#[test]
fn a_spot_of_the_scene_is_found_on_the_picture() {
    let eye = Eye {
        turn: 30.0,
        tip: 20.0,
        near: 0.6,
        at: [0.1, 0.0, 0.0],
        ..Eye::default()
    };
    let at = [0.25, 0.2, 0.1];
    let s = Scene {
        eye,
        ..scene(vec![thing(
            ball(0.02),
            at,
            Skin {
                glow: 1.0,
                ..Skin::default()
            },
        )])
    };
    let p = picture(&s, 200, 120);
    let [x, y] = eye.spot(at, 200, 120).unwrap();
    assert_eq!(pixel(&p, 200, x as usize, y as usize)[3], 255);
    assert_eq!(pixel(&p, 200, x as usize + 6, y as usize)[3], 0);
    assert!(eye.spot([0.0, 0.0, 500.0], 200, 120).is_none());
}

#[test]
fn a_scene_without_any_sense_still_gives_a_picture() {
    let odd = [f32::NAN, f32::INFINITY, -1.0, 0.0, 1e30, 1e-30];
    assert_eq!(picture(&Scene::default(), 8, 8), vec![0; 256]);
    assert!(picture(&mixed(), 0, 8).is_empty());
    for a in odd {
        for b in odd {
            let mut s = mixed();
            s.things[0].place = Place::at([a, b, 0.0]);
            s.things[1].place = Place::sized([a, b, 1.0]);
            s.things[2].skin = Skin {
                tone: [a, b, a],
                rough: a,
                metal: b,
                glow: b,
                alpha: a,
                coat: b,
                ..Skin::default()
            };
            assert_eq!(picture(&s, 40, 30).len(), 4800);
            s = mixed();
            s.eye = Eye {
                near: a,
                turn: b,
                tip: a,
                roll: b,
                zoom: a,
                at: [b, a, 0.0],
            };
            assert_eq!(picture(&s, 40, 30).len(), 4800);
            s = mixed();
            let sky = [[a, b, a]; 3];
            s.lamp = Lamp {
                turn: a,
                up: b,
                strength: a,
                warm: b,
                soft: a,
                fill: b,
                rim: a,
                shade: b,
                sky,
                with_eye: false,
            };
            s.ground = Some(Ground {
                high: a,
                tone: [b; 3],
                alpha: a,
            });
            assert_eq!(picture(&s, 40, 30).len(), 4800);
        }
    }
    let m = Mesh {
        points: vec![[0.0; 3]; 3],
        faces: vec![[0, 1, 9]],
        ..Mesh::default()
    };
    assert_eq!(
        picture(
            &scene(vec![thing(Arc::new(m), [0.0; 3], Skin::default())]),
            8,
            8
        ),
        vec![0; 256]
    );
}

#[test]
fn nothing_jumps_while_a_scene_turns_slowly() {
    let mut s = mixed();
    s.things.remove(4);
    let all: Vec<Vec<u8>> = (0..6)
        .map(|i| {
            s.eye.turn = 10.0 + i as f32 * 0.05;
            picture(&s, 200, 160)
        })
        .collect();
    let jump = |i: usize| {
        let v = |f: usize| all[f][i] as i32;
        (1..5)
            .map(|k| (v(k + 1) - 2 * v(k) + v(k - 1)).abs())
            .max()
            .unwrap_or(0)
    };
    // One coverage spot of a pixel is a sixteenth of its colour.
    let high = (0..all[0].len()).filter(|i| jump(*i) > 48).count();
    assert!(high < all[0].len() / 1000, "{high} values jump");
}
