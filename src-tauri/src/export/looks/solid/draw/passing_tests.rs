use super::super::scene::Scene;
use super::super::shapes::card;
use super::super::tests::{pixel, scene, skin, thing};
use super::super::{Eye, Picture, Skin};
use super::picture;
use std::sync::Arc;

#[test]
fn a_plain_card_has_no_seam_while_the_eye_flies_past() {
    for size in [[1.2, 0.7], [0.9, 0.9]] {
        for (from, to) in [(-30.0, -24.0), (-50.0, -49.0), (10.0, 13.0)] {
            let page = Picture::new([64, 64], vec![255; 64 * 64 * 4]).unwrap();
            let white = Skin {
                glow: 1.0,
                picture: Some(Arc::new(page)),
                ..skin(0x000000, 0.7)
            };
            let one = thing(card(size[0], size[1], 0.01, 0.0, 0.0), [0.0; 3], white);
            let mut s = scene(vec![one]);
            s.eye.near = 0.4;
            s.eye.turn = from;
            s.then = Some(Eye { turn: to, ..s.eye });
            let p = picture(&s, 320, 200);
            let inside = |x: usize, y: usize| {
                let on = |x: usize, y: usize| pixel(&p, 320, x, y)[3] == 255;
                (1..6).all(|d| on(x - d, y) && on(x + d, y) && on(x, y - d) && on(x, y + d))
            };
            let all = (6..194).flat_map(|y| (6..314).map(move |x| (x, y)));
            let bad: Vec<_> = all
                .filter(|(x, y)| inside(*x, *y) && pixel(&p, 320, *x, *y)[1] < 250)
                .map(|(x, y)| (x, y, pixel(&p, 320, x, y)))
                .collect();
            assert!(
                bad.is_empty(),
                "{from} to {to}: {} {:?}",
                bad.len(),
                &bad[..8]
            );
        }
    }
}

#[test]
fn a_picture_that_goes_by_looks_like_the_mean_of_many_that_stand_still() {
    // Dark on its left and bright on its right, with a wide band across.
    let one = |i: u32| {
        let (x, y) = (i % 64, i / 64);
        let v = (40 + x * 3 + if (24..40).contains(&y) { 20 } else { 0 }) as u8;
        [v, v, v, 255]
    };
    let page = Picture::new([64, 64], (0..64 * 64).flat_map(one).collect()).unwrap();
    let page = Arc::new(page.alone());
    for alpha in [1.0, 0.9] {
        let screen = Skin {
            glow: 0.86,
            alpha,
            picture: Some(page.clone()),
            ..skin(0xffffff, 0.3)
        };
        let one = thing(card(1.3, 0.73, 0.01, 0.0, 0.002), [0.0; 3], screen);
        goes_by_as_its_mean(scene(vec![one]), alpha);
    }
}

fn goes_by_as_its_mean(mut s: Scene, alpha: f32) {
    let (w, h) = (480, 270);
    let eye = s.eye;
    let at = |turn: f32| Eye {
        turn,
        tip: 4.0,
        ..eye
    };
    let (from, to) = (-40.0, -38.0);
    let (first, last) = (at(from), at(to));
    let mut mean = vec![0.0f32; w * h * 4];
    const MANY: usize = 32;
    for i in 0..MANY {
        s.eye = at(from + (to - from) * ((i as f32 + 0.5) / MANY as f32 * 2.0 - 1.0));
        let p = picture(&s, w, h);
        mean.iter_mut()
            .zip(&p)
            .for_each(|(m, v)| *m += *v as f32 / MANY as f32);
    }
    s.eye = first;
    s.then = Some(last);
    let p = picture(&s, w, h);
    let off = |x: usize, y: usize| {
        let i = (y * w + x) * 4;
        (0..4).fold(0.0f32, |m, c| m.max((p[i + c] as f32 - mean[i + c]).abs()))
    };
    let whole = mean.iter().skip(3).step_by(4).copied().fold(0.0, f32::max);
    let mut bad: Vec<_> = (0..w * h)
        // Along its rim a pixel has only its sixteen spots.
        .filter(|i| mean[i * 4 + 3] > whole - 0.5)
        .map(|i| (off(i % w, i / w), i % w, i / w))
        .filter(|b| b.0 > 14.0)
        .collect();
    bad.sort_by(|a, b| b.0.total_cmp(&a.0));
    let show = |(o, x, y): &(f32, usize, usize)| {
        let i = (y * w + x) * 4;
        format!("{x},{y}: {o:.0} {:?} for {:.0}", &p[i..i + 4], mean[i])
    };
    let worst: Vec<_> = bad.iter().take(24).map(show).collect();
    assert!(bad.is_empty(), "{alpha}: {} {worst:#?}", bad.len());
}
