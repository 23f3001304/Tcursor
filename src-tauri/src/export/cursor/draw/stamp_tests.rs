use super::*;
use crate::export::cursor::draw::sprite::CursorSprite;

const N: u32 = 24;
const ALL: Clip = (0, 0, N as i32, N as i32);

fn white(w: u32, h: u32, hot: (f32, f32)) -> CursorSprite {
    CursorSprite::new(vec![255; (w * h * 4) as usize], w, h, hot, h)
}

fn numbered() -> CursorSprite {
    let bgra = (0..9u8).flat_map(|i| [0, 0, 20 * i + 20, 255]).collect();
    CursorSprite::new(bgra, 3, 3, (0.5, 0.5), 3)
}

fn still(at: (f32, f32)) -> Stamp {
    Stamp {
        at,
        scale: (1.0, 1.0),
        angle_deg: 0.0,
        alpha: 1.0,
    }
}

fn drawn(spr: &CursorSprite, s: Stamp, clip: Clip) -> (Vec<u8>, Option<[u32; 4]>) {
    let mut px = vec![0u8; (N * N * 4) as usize];
    let mut out = Canvas::new(N, N);
    out.stamp(spr, s, clip);
    let used = out.paint(&mut px);
    (px, used)
}

fn px(out: &[u8], x: u32, y: u32) -> [u8; 4] {
    let i = ((y * N + x) * 4) as usize;
    [out[i], out[i + 1], out[i + 2], out[i + 3]]
}

fn weight(out: &[u8]) -> (f32, f32, f32) {
    let (mut sum, mut x, mut y) = (0.0, 0.0, 0.0);
    for (i, p) in out.chunks_exact(4).enumerate() {
        let a = p[3] as f32 / 255.0;
        sum += a;
        x += a * ((i as u32 % N) as f32 + 0.5);
        y += a * ((i as u32 / N) as f32 + 0.5);
    }
    (sum, x / sum, y / sum)
}

#[test]
fn at_its_own_size_on_whole_pixels_it_is_the_sprite_itself() {
    let (out, used) = drawn(&numbered(), still((5.5, 5.5)), ALL);
    for i in 0..9u32 {
        let p = px(&out, 4 + i % 3, 4 + i / 3);
        assert_eq!(p, [0, 0, 20 * i as u8 + 20, 255], "texel {i}");
    }
    assert_eq!(out.chunks(4).filter(|p| p[3] > 0).count(), 9);
    let r = used.expect("something was drawn");
    assert!(r[0] <= 4 && r[1] <= 4 && r[2] >= 7 && r[3] >= 7, "{r:?}");
}

#[test]
fn a_turn_goes_clockwise_about_the_hotspot() {
    let turned = |deg| {
        let s = Stamp {
            angle_deg: deg,
            ..still((5.5, 5.5))
        };
        drawn(&numbered(), s, ALL).0
    };
    let (none, quarter, half) = (turned(0.0), turned(90.0), turned(180.0));
    for i in 0..3u32 {
        for j in 0..3u32 {
            let from = px(&none, 4 + j, 6 - i)[2] as i32;
            assert!((px(&quarter, 4 + i, 4 + j)[2] as i32 - from).abs() <= 2);
            let from = px(&none, 6 - i, 6 - j)[2] as i32;
            assert!((px(&half, 4 + i, 4 + j)[2] as i32 - from).abs() <= 2);
        }
    }
}

#[test]
fn it_moves_by_fractions_of_a_pixel_not_in_jumps() {
    let spr = white(8, 8, (0.5, 0.5));
    for tenth in 0..=10 {
        let x = 10.0 + tenth as f32 / 10.0;
        let (out, _) = drawn(&spr, still((x, 12.0)), ALL);
        let (sum, cx, cy) = weight(&out);
        assert!((cx - x).abs() < 0.02, "at {x}: centre {cx}");
        assert!((cy - 12.0).abs() < 0.02, "at {x}: centre {cy}");
        assert!((sum - 64.0).abs() < 1.0, "at {x}: weight {sum}");
    }
}

#[test]
fn a_big_sprite_shrinks_smoothly_and_keeps_its_weight() {
    let mut bgra = Vec::new();
    for i in 0..200u32 * 200 {
        let line = (i / 200) % 4 < 2;
        bgra.extend_from_slice(&[if line { 255 } else { 0 }; 3]);
        bgra.push(255);
    }
    let spr = CursorSprite::new(bgra, 200, 200, (0.5, 0.5), 200);
    let s = Stamp {
        scale: (0.08, 0.08),
        ..still((12.0, 12.0))
    };
    let (out, _) = drawn(&spr, s, ALL);
    for y in 7..17 {
        let p = px(&out, 12, y);
        assert!((108..=148).contains(&p[0]), "row {y} is gray, got {p:?}");
        assert_eq!(p[3], 255);
    }
    let (sum, ..) = weight(&out);
    assert!((sum - 256.0).abs() < 8.0, "16 by 16 pixels, got {sum}");
}

#[test]
fn a_soft_edge_carries_its_own_colour_without_a_dark_halo() {
    let mut bgra = vec![0u8; 5 * 5 * 4];
    bgra[(2 * 5 + 2) * 4..(2 * 5 + 3) * 4].copy_from_slice(&[255; 4]);
    let spr = CursorSprite::new(bgra, 5, 5, (0.5, 0.5), 5);
    let s = Stamp {
        angle_deg: 45.0,
        ..still((11.8, 11.3))
    };
    let (out, _) = drawn(&spr, s, ALL);
    let soft = out.chunks_exact(4).filter(|p| p[3] > 0);
    assert!(soft.clone().count() > 1, "it straddles several pixels");
    for p in soft {
        assert!(p[0] + 1 >= p[3], "white stays white: {p:?}");
    }
}

#[test]
fn the_clip_box_is_never_crossed() {
    let spr = white(12, 12, (0.5, 0.5));
    let s = Stamp {
        angle_deg: 30.0,
        ..still((12.0, 12.0))
    };
    let (out, used) = drawn(&spr, s, (0, 0, 12, 14));
    for (i, p) in out.chunks_exact(4).enumerate() {
        let (x, y) = (i as u32 % N, i as u32 / N);
        assert!(p[3] == 0 || (x < 12 && y < 14), "painted at {x},{y}");
    }
    let r = used.expect("something was drawn");
    assert!(r[2] <= 12 && r[3] <= 14, "{r:?}");
}

#[test]
fn a_canvas_is_equal_only_to_one_that_paints_the_same() {
    let (a, b) = (white(8, 8, (0.5, 0.5)), white(8, 8, (0.5, 0.5)));
    let of = |spr: &CursorSprite, x: f32| {
        let mut c = Canvas::new(N, N);
        c.stamp(spr, still((x, 4.0)), ALL);
        c
    };
    assert!(of(&a, 4.0) == of(&a, 4.0));
    assert!(of(&a, 4.0) != of(&a, 4.01), "it moved a little");
    assert!(of(&a, 4.0) != of(&b, 4.0), "another sprite");
    assert!(of(&a, 4.0) != Canvas::new(N, N), "it went away");
}

#[test]
fn empty_space_around_a_sprite_is_never_visited() {
    let mut bgra = vec![0u8; 40 * 40 * 4];
    for y in 10..14 {
        bgra[(y * 40 + 10) * 4..(y * 40 + 14) * 4].fill(255);
    }
    let spr = CursorSprite::new(bgra, 40, 40, (0.25, 0.25), 40);
    let (out, used) = drawn(&spr, still((4.0, 4.0)), ALL);
    assert_eq!(px(&out, 4, 4), [255; 4]);
    let r = used.expect("something was drawn");
    assert!(r[2] <= 10 && r[3] <= 10, "a small box, got {r:?}");
}

#[test]
fn nonsense_draws_nothing() {
    let spr = white(3, 3, (0.5, 0.5));
    let bad = |at, k: f32, alpha| Stamp {
        at,
        scale: (k, k),
        angle_deg: 45.0,
        alpha,
    };
    for s in [
        bad((5.0, 5.0), 0.0, 1.0),
        bad((5.0, 5.0), -1.0, 1.0),
        bad((900.0, 900.0), 1.0, 1.0),
        bad((f32::NAN, 5.0), 1.0, 1.0),
        bad((5.0, 5.0), 1.0, 0.0),
    ] {
        let (out, used) = drawn(&spr, s, ALL);
        assert!(out.iter().all(|&v| v == 0) && used.is_none(), "{s:?}");
    }
}
