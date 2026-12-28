use super::{cropped, cut, good, joined, seam, Pixels};
use crate::make::fake::ball;

fn alpha(p: &Pixels, x: usize, y: usize) -> u8 {
    p.at(x, y)[3]
}

#[test]
fn a_thing_on_a_plain_ground_is_cut_out_with_its_hole() {
    let p = ball(400, 300, 0);
    let out = cut(&p).unwrap();
    assert!(good(&out));
    assert_eq!(alpha(&out, 3, 3), 0);
    assert_eq!(alpha(&out, 200, 150), 0, "one sees through the hole");
    assert_eq!(out.at(200 + 60, 150), [200, 30, 40, 255]);
    let small = cropped(&out);
    assert!((180..=188).contains(&small.w), "{}", small.w);
    assert!((180..=188).contains(&small.h), "{}", small.h);
}

// The edge must look on black as if the ball had been painted on black.
#[test]
fn the_edge_keeps_nothing_of_the_ground() {
    let (p, black) = (ball(400, 300, 0), [200.0, 30.0, 40.0]);
    let out = cut(&p).unwrap();
    let (cx, cy, r) = (200.0f32, 150.0f32, 90.0f32);
    let mut worst = 0.0f32;
    for y in 0..300 {
        for x in 0..400 {
            let far = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy);
            let a = (r - far + 0.5).clamp(0.0, 1.0) * (far - r * 0.35 + 0.5).clamp(0.0, 1.0);
            let c = out.at(x, y);
            for k in 0..3 {
                let is = c[k] as f32 * c[3] as f32 / 255.0;
                worst = worst.max((is - black[k] * a).abs());
            }
        }
    }
    assert!(worst < 14.0, "{worst}");
}

#[test]
fn a_soft_shadow_under_a_thing_goes_too() {
    let own = ball(400, 300, 0);
    let p = Pixels::new(400, 300, |x, y| {
        let c = own.at(x, y);
        let far = ((x as f32 - 200.0) / 150.0).hypot((y as f32 - 245.0) / 28.0);
        let k = 1.0 - 0.3 * (1.0 - far).clamp(0.0, 1.0);
        match c[0] as i32 - c[2] as i32 {
            ..=30 => [0, 1, 2, 3].map(|i| if i < 3 { (c[i] as f32 * k) as u8 } else { 255 }),
            _ => c,
        }
    });
    let out = cut(&p).unwrap();
    assert_eq!(alpha(&out, 200, 255), 0);
    assert_eq!(alpha(&out, 110, 246), 0);
    assert_eq!(alpha(&out, 200, 220), 255);
}

// A disc in the middle of 400 x 300, from how far a place is from its rim. Inside that is less than 0.
fn disc(own: impl Fn(f32) -> [f32; 3], ground: impl Fn(f32) -> f32) -> Pixels {
    Pixels::new(400, 300, |x, y| {
        let far = (x as f32 - 199.5).hypot(y as f32 - 149.5) - 90.0;
        let (a, g) = ((0.5 - far).clamp(0.0, 1.0), ground(far));
        let [r, g, b] = own(far).map(|v| (v * a + g * (1.0 - a)).round() as u8);
        [r, g, b, 255]
    })
}

#[test]
fn a_steep_shadow_around_a_thing_leaves_nothing_behind() {
    let dark = |far: f32| 226.0 * (1.0 - 0.45 * (-(far.max(0.0) / 11.0).powi(2)).exp());
    let out = cut(&disc(|_| [200.0, 40.0, 40.0], dark)).unwrap();
    for x in 0..400 {
        let ([r, g, _, a], far) = (out.at(x, 150), (x as f32 - 199.5).abs() - 90.0);
        assert!(a == 0 || far < 2.0, "{x} is {a}");
        assert!(a < 30 || r > g + 120, "{x} is grey");
    }
}

#[test]
fn a_shine_as_light_as_the_ground_is_no_hole() {
    let shine = |far: f32| [90.0 + 136.0 * (-far / 90.0).clamp(0.0, 1.0).sqrt(); 3];
    let out = cut(&disc(shine, |_| 226.0)).unwrap();
    assert_eq!(alpha(&out, 200, 150), 255);
    assert_eq!(alpha(&out, 150, 150), 255);
    assert_eq!(alpha(&out, 60, 150), 0);
}

#[test]
fn a_picture_without_a_plain_ground_is_not_cut() {
    let p = Pixels::new(200, 200, |x, y| {
        let v = ((x * 37 + y * 91) % 256) as u8;
        [v, v.wrapping_mul(3), 255 - v, 255]
    });
    assert!(cut(&p).is_none_or(|out| !good(&out)));
    let flat = Pixels::new(100, 100, |_, _| [220, 220, 220, 255]);
    assert!(cut(&flat).is_none_or(|out| !good(&out)));
}

fn rough(x: usize, y: usize) -> u8 {
    let n = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
    let n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    (n >> 24) as u8 / 8
}

#[test]
fn a_surface_with_a_seam_gets_none_and_one_without_stays() {
    let p = Pixels::new(320, 240, |x, y| {
        let v = 60 + (x * 90 / 320) as u8 + (y * 60 / 240) as u8 + rough(x, y);
        [v, v / 2, 90, 255]
    });
    assert!(seam::shows(&p));
    let out = joined(&p);
    assert!(!seam::shows(&out));
    assert_eq!((out.w, out.h), (304, 228));
    assert_eq!(joined(&out), out);
}

#[test]
fn a_small_copy_keeps_colours_beside_holes() {
    let p = Pixels::new(40, 20, |x, _| match x % 2 {
        0 => [240, 10, 10, 255],
        _ => [0, 0, 0, 0],
    });
    let small = p.small(20);
    assert_eq!((small.w, small.h), (20, 10));
    assert_eq!(small.at(5, 5), [240, 10, 10, 128]);
    assert_eq!(small.on(0).at(5, 5), [120, 5, 5, 255]);
}

// The painter gives the place back a little lighter than it was. Where the thing stood there is then no
// lighter patch.
#[test]
fn a_hole_is_filled_in_the_light_of_its_surroundings() {
    let wall = |x: usize| 60 + (x / 4) as u8;
    let thing = |x: usize, y: usize| (80..120).contains(&x) && (40..90).contains(&y);
    let whole = Pixels::new(200, 130, |x, y| match thing(x, y) {
        true => [250, 20, 20, 255],
        false => [wall(x), wall(x), 40, 255],
    });
    let front = Pixels::new(200, 130, |x, y| [250, 20, 20, thing(x, y) as u8 * 255]);
    let painted = Pixels::new(100, 65, |x, _| {
        [wall(2 * x) + 24, wall(2 * x) + 24, 64, 255]
    });
    let back = super::healed(&whole, &front, &painted);
    assert_eq!(back.at(10, 10), whole.at(10, 10));
    for x in [78, 82, 100, 118, 122] {
        let c = back.at(x, 60);
        assert!(
            c[0].abs_diff(wall(x)) <= 3 && c[2].abs_diff(40) <= 3,
            "{x}: {c:?}"
        );
    }
}
