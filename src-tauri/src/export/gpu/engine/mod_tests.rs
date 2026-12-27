use super::*;
use crate::export::color::{bgra_to_nv12, Matrix};
use crate::export::gpu::frame::{Nv12, Outgoing, Pixels};
use crate::export::gpu::stage::*;
use crate::export::types::RectF;

fn card() -> Option<GpuEngine> {
    let e = GpuEngine::new(64, 48);
    if e.is_none() {
        eprintln!("no graphics card here: nothing to compare");
    }
    e
}

fn waves(w: u32, h: u32) -> Vec<u8> {
    let wave = |v: u32, n: f32| ((v as f32 / n).sin() * 90.0 + 128.0) as u8;
    (0..w * h)
        .flat_map(|i| {
            let (x, y) = (i % w, i / w);
            [wave(x, 9.0), wave(y, 7.0), wave(x + y, 11.0), 255]
        })
        .collect()
}

fn scene() -> Stage {
    let mut s = Stage::new(64, 48, [40, 40, 40, 255], (waves(128, 96), 128, 96));
    s.webcam(&waves(48, 32), 48, 32);
    s.scene.screen = panel(8.0, 6.0, 40.0, 30.0, 1.0);
    s.scene.screen.radius = 5.0;
    s.scene.camera = panel(40.0, 26.0, 18.0, 18.0, 0.9);
    s.scene.camera.radius = 9.0;
    s
}

fn worst(a: &[u8], b: &[u8]) -> (i32, f32) {
    let d = a.iter().zip(b).map(|(a, b)| (*a as i32 - *b as i32).abs());
    let (most, sum) = d.fold((0, 0i64), |(m, s), v| (m.max(v), s + v as i64));
    (most, sum as f32 / a.len() as f32)
}

#[test]
fn the_card_and_the_slow_way_draw_the_same_frame() {
    let s = scene();
    let shots = s.shots();
    let [(_, cpu), (_, gpu)] = &shots[..] else {
        return;
    };
    let (_, mean) = worst(cpu, gpu);
    assert!(mean < 1.5, "mean difference {mean}");
    for (x, y) in [(2u32, 2u32), (20, 14), (30, 28), (48, 34)] {
        let (a, b) = (at(cpu, 64, x, y), at(gpu, 64, x, y));
        let (most, _) = worst(&a, &b);
        assert!(most <= 6, "({x},{y}): {a:?} vs {b:?}");
    }
}

#[test]
fn window_and_webcam_are_as_bright_as_the_user_wants_and_nothing_else_changes() {
    let mut s = scene();
    s.scene.camera.alpha = 1.0;
    let shots = |light: [f32; 2]| -> Vec<Vec<u8>> {
        let f = FrameIn { light, ..s.frame() };
        let all = s.engines().into_iter();
        all.map(|(_, mut e)| shot(e.as_mut(), &f, Pixels::Bgra))
            .collect()
    };
    let half = |a: &[u8], b: &[u8]| {
        let mut both = a.iter().zip(b).take(3);
        both.all(|(a, b)| (*a as i32 / 2 - *b as i32).abs() <= 2)
    };
    let usual = shots([1.0; 2]);
    for (a, b) in usual.iter().zip(&shots([0.5, 1.0])) {
        assert!(half(&at(a, 64, 20, 14), &at(b, 64, 20, 14)));
        assert_eq!(at(a, 64, 48, 34), at(b, 64, 48, 34));
        assert_eq!(at(a, 64, 1, 1), at(b, 64, 1, 1));
    }
    for (a, b) in usual.iter().zip(&shots([1.0, 0.5])) {
        assert!(half(&at(a, 64, 49, 35), &at(b, 64, 49, 35)));
        assert_eq!(at(a, 64, 20, 14), at(b, 64, 20, 14));
    }
}

#[test]
fn packed_frames_hold_the_same_picture_as_whole_colour_ones() {
    let Some(mut e) = card() else { return };
    let s = scene();
    let whole = shot(&mut e, &s.frame(), Pixels::Bgra);
    let packed = shot(&mut e, &s.frame(), Pixels::Nv12);
    assert_eq!(packed.len(), 64 * 48 * 3 / 2);
    let (most, mean) = worst(&packed, &bgra_to_nv12(&whole, 64, 48));
    assert!(most <= 2 && mean < 0.6, "most {most}, mean {mean}");
}

#[test]
fn an_odd_width_is_packed_without_a_slant() {
    for (w, h) in [(62u32, 34u32), (66, 38), (126, 70)] {
        let Some(mut e) = GpuEngine::new(w, h) else {
            return;
        };
        let mut s = Stage::new(w, h, [0, 0, 0, 255], (waves(w, h), w, h));
        s.scene.screen = panel(0.0, 0.0, w as f32, h as f32, 1.0);
        let whole = shot(&mut e, &s.frame(), Pixels::Bgra);
        assert_eq!(whole.len(), (w * h * 4) as usize);
        let packed = shot(&mut e, &s.frame(), Pixels::Nv12);
        let (most, _) = worst(&packed, &bgra_to_nv12(&whole, w, h));
        assert!(most <= 2, "{w}x{h}: {most}");
    }
}

#[test]
fn many_frames_in_flight_each_come_back_as_themselves() {
    let Some(mut e) = card() else { return };
    let mut s = Stage::new(64, 48, [0, 0, 0, 255], (solid(64, 48, [0; 4]), 64, 48));
    s.scene.screen = panel(0.0, 0.0, 64.0, 48.0, 1.0);
    let gray = |k: usize| 20 + (k as u8 % 10) * 20;
    let mut waiting = std::collections::VecDeque::new();
    for k in 0..40 {
        s.screen.0 = bgra_to_nv12(&solid(64, 48, [gray(k); 4]), 64, 48);
        waiting.push_back((k, e.render(&s.frame(), Pixels::Bgra).expect("sent")));
        if waiting.len() == 3 {
            let (k, r) = waiting.pop_front().expect("three");
            let p = r.read(|px| at(px, 64, 32, 24)).expect("read");
            assert!((p[0] as i32 - gray(k) as i32).abs() <= 2, "{k}: {p:?}");
        }
    }
}

#[test]
fn a_dissolve_meets_in_the_middle_for_both_kinds_of_cut() {
    let old = bgra_to_nv12(&solid(64, 48, [200, 200, 200, 255]), 64, 48);
    let mut s = Stage::new(64, 48, [0, 0, 0, 255], (solid(64, 48, [40; 4]), 64, 48));
    s.scene.screen = panel(0.0, 0.0, 64.0, 48.0, 1.0);
    let gone = Outgoing {
        px: &old,
        shown: s.scene.src,
        live: 0.25,
    };
    for (name, mut e) in s.engines() {
        let clip = FrameIn {
            clip: Some(gone),
            ..s.frame()
        };
        let span = FrameIn {
            span: Some(gone),
            ..s.frame()
        };
        for f in [clip, span] {
            let p = at(&shot(e.as_mut(), &f, Pixels::Bgra), 64, 32, 24);
            assert!((156..=164).contains(&p[0]), "{name}: {p:?}");
        }
    }
}

#[test]
fn the_recordings_own_matrix_decides_its_colours() {
    let Some(mut e) = card() else { return };
    let red = [49, 60, 224, 255];
    let mut s = Stage::new(64, 48, [0, 0, 0, 255], (solid(64, 48, red), 64, 48));
    s.scene.screen = panel(0.0, 0.0, 64.0, 48.0, 1.0);
    let right = at(&shot(&mut e, &s.frame(), Pixels::Bgra), 64, 32, 24);
    assert!(worst(&right, &red).0 <= 3, "{right:?}");
    let wrong = FrameIn {
        screen: Nv12 {
            matrix: Matrix::Bt601,
            ..s.frame().screen
        },
        ..s.frame()
    };
    let wrong = at(&shot(&mut e, &wrong, Pixels::Bgra), 64, 32, 24);
    assert!(worst(&wrong, &red).0 > 8, "a different matrix: {wrong:?}");
}

#[test]
fn fine_lines_shrink_to_an_even_gray_instead_of_sparkling() {
    let Some(mut e) = GpuEngine::new(64, 64) else {
        return;
    };
    let lines: Vec<u8> = (0..256u32 * 256)
        .flat_map(|i| [if (i / 256) % 2 == 0 { 255 } else { 0 }; 4])
        .collect();
    let mut s = Stage::new(64, 64, [0, 0, 0, 255], (lines, 256, 256));
    s.scene.screen = panel(0.0, 0.0, 64.0, 64.0, 1.0);
    let out = shot(&mut e, &s.frame(), Pixels::Bgra);
    let mid: Vec<u8> = (8..56).map(|y| at(&out, 64, 32, y)[0]).collect();
    let (lo, hi) = (mid.iter().min(), mid.iter().max());
    assert!(lo >= Some(&110) && hi <= Some(&145), "{lo:?}..{hi:?}");
}

#[test]
fn a_moving_edge_moves_by_less_than_a_pixel_at_a_time() {
    let Some(mut e) = card() else { return };
    let mut s = Stage::new(64, 48, [0, 0, 0, 255], (solid(64, 48, [255; 4]), 64, 48));
    let mut seen = Vec::new();
    for tenth in 0..10 {
        s.scene.screen = panel(10.0 + tenth as f32 / 10.0, 4.0, 40.0, 40.0, 1.0);
        let out = shot(&mut e, &s.frame(), Pixels::Bgra);
        seen.push(at(&out, 64, 10, 24)[0]);
    }
    let falling = seen.windows(2).all(|w| w[0] > w[1]);
    assert!(falling, "every tenth of a pixel shows: {seen:?}");
}

#[test]
fn the_background_is_sent_again_only_when_it_is_a_different_one() {
    let Some(mut e) = card() else { return };
    let mut s = Stage::new(64, 48, [10; 4], (solid(4, 4, [0; 4]), 4, 4));
    let first = shot(&mut e, &s.frame(), Pixels::Bgra);
    s.bg = solid(64, 48, [90, 90, 90, 255]);
    let same = shot(&mut e, &s.frame(), Pixels::Bgra);
    s.bg_rev += 1;
    let changed = shot(&mut e, &s.frame(), Pixels::Bgra);
    assert_eq!((first[0], same[0], changed[0]), (10, 10, 90));
}

#[test]
fn a_panel_far_outside_the_frame_is_simply_not_there() {
    let mut s = Stage::new(64, 48, [30, 30, 30, 255], (solid(4, 4, [255; 4]), 4, 4));
    s.scene.screen = panel(-500.0, 900.0, 40.0, 40.0, 1.0);
    s.scene.src = RectF {
        x: 0.0,
        y: 0.0,
        w: 0.0,
        h: 0.0,
    };
    for (name, out) in s.shots() {
        assert!(out.iter().all(|&v| v == 30 || v == 255), "{name}");
        assert_eq!(at(&out, 64, 30, 20), [30, 30, 30, 255], "{name}");
    }
}
