use super::*;

const W: usize = 480;
const H: usize = 270;

// A disc with hairs on it, before a wall with a pattern.
fn truth(x: f32, y: f32) -> f32 {
    let (dx, dy) = (x - 240.0, y - 150.0);
    let (far, turn) = (dx.hypot(dy), dy.atan2(dx));
    let disc = (70.0 - far + 0.5).clamp(0.0, 1.0);
    let hair = (turn * 60.0).sin() > 0.93 && (69.0..80.0).contains(&far);
    disc.max(if hair { 1.0 } else { 0.0 })
}

fn wall(x: usize, y: usize) -> [f32; 3] {
    let v = ((x / 20 + y / 20) % 2) as f32 * 0.1;
    [0.62 + v, 0.68 + v, 0.75 + v]
}

fn picture() -> (Vec<u8>, Vec<f32>) {
    let mut all = Vec::new();
    let mut shares = Vec::new();
    for i in 0..W * H {
        let (x, y) = (i % W, i / W);
        let a = truth(x as f32 + 0.5, y as f32 + 0.5);
        let own = [0.20, 0.12, 0.10];
        let wall = wall(x, y);
        all.extend((0..3).map(|c| ((own[c] * a + wall[c] * (1.0 - a)) * 255.0).round() as u8));
        shares.push(a);
    }
    (all, shares)
}

// What a model would say: sixteen times fewer points.
fn coarse(shares: &[f32]) -> Mask {
    let (w, h) = (W / 4, H / 4);
    let cell = |i: usize| {
        let (x, y) = (i % w * 4, i / w * 4);
        let all: f32 = (0..16).map(|k| shares[(y + k / 4) * W + x + k % 4]).sum();
        (all / 16.0 * 255.0) as u8
    };
    Mask {
        w,
        h,
        px: (0..w * h).map(cell).collect(),
    }
}

fn wrong(got: &[u8], shares: &[f32]) -> f32 {
    let off = got
        .iter()
        .zip(shares)
        .map(|(g, s)| (*g as f32 / 255.0 - s).abs());
    off.sum::<f32>() / got.len() as f32 * 1000.0
}

#[test]
fn a_coarse_mask_comes_to_the_edge_of_the_picture() {
    let (rgb, shares) = picture();
    let mask = coarse(&shares);
    let large = Mask {
        w: W,
        h: H,
        px: vec![255; W * H],
    };
    assert!(whole(&rgb, (W, H), &large).iter().all(|v| *v == 255));
    let plain: Vec<u8> = (0..W * H)
        .map(|i| {
            let on = |v: usize, all: usize| (v as f32 + 0.5) / all as f32;
            (mask.at(on(i % W, W), on(i / W, H)) * 255.0) as u8
        })
        .collect();
    let fine = whole(&rgb, (W, H), &mask);
    let (before, after) = (wrong(&plain, &shares), wrong(&fine, &shares));
    assert!(after < before * 0.4, "{before} became {after}");
}

#[test]
fn an_edge_between_two_colours_that_are_equally_bright_is_sharp() {
    let on = |i: usize| (i % W).abs_diff(240) < 80 && (i / W).abs_diff(130) < 60;
    let tone = |i: usize| if on(i) { [220, 40, 40] } else { [94, 94, 94] };
    let rgb: Vec<u8> = (0..W * H).flat_map(tone).collect();
    let shares: Vec<f32> = (0..W * H).map(|i| on(i) as u8 as f32).collect();
    let fine = whole(&rgb, (W, H), &coarse(&shares));
    let row = |x: usize| fine[130 * W + x];
    assert!(row(161) > 240 && row(160) < 15, "{} {}", row(161), row(160));
    assert!(wrong(&fine, &shares) < 0.5, "{}", wrong(&fine, &shares));
}

#[test]
fn nothing_is_left_around_it_and_no_hole_is_in_it() {
    let (rgb, shares) = picture();
    let fine = whole(&rgb, (W, H), &coarse(&shares));
    for (i, v) in fine.iter().enumerate() {
        let far = ((i % W) as f32 - 240.0).hypot((i / W) as f32 - 150.0);
        assert!(far < 92.0 || *v == 0, "{far}: {v}");
        assert!(far > 64.0 || *v > 250, "{far}: {v}");
    }
}

#[test]
fn an_object_at_the_border_and_an_empty_mask_are_no_trouble() {
    let rgb = vec![128; 64 * 40 * 3];
    let none = Mask {
        w: 16,
        h: 10,
        px: vec![0; 160],
    };
    assert_eq!(whole(&rgb, (64, 40), &none), vec![0; 64 * 40]);
    let all = Mask {
        px: vec![255; 160],
        ..none
    };
    assert_eq!(whole(&rgb, (64, 40), &all), vec![255; 64 * 40]);
}

#[test]
fn a_dark_rim_before_a_dark_wall_stays_with_its_thing() {
    // A white disc in a black ring that is eight points wide, before stones that are nearly as dark.
    let far = |i: usize| ((i % W) as f32 + 0.5 - 240.0).hypot((i / W) as f32 + 0.5 - 135.0);
    let stone = |i: usize| 14 + (i % W / 9 * 7 + i / W / 7 * 5) % 4 * 6;
    let tone = |i: usize| match far(i) {
        f if f < 72.0 => 235,
        f if f < 80.0 => 12,
        _ => stone(i) as u8,
    };
    let rgb: Vec<u8> = (0..W * H).flat_map(|i| [tone(i); 3]).collect();
    let shares: Vec<f32> = (0..W * H)
        .map(|i| (80.5 - far(i)).clamp(0.0, 1.0))
        .collect();
    let fine = whole(&rgb, (W, H), &coarse(&shares));
    let ring = (0..W * H).filter(|i| (73.0..77.0).contains(&far(*i)));
    let (many, there) = ring.fold((0, 0), |(n, t), i| (n + 1, t + (fine[i] > 200) as i32));
    assert!(there as f32 > many as f32 * 0.95, "{there} of {many}");
    let beside = (0..W * H)
        .filter(|i| far(*i) > 86.0 && fine[*i] > 40)
        .count();
    assert!(beside < 20, "{beside} specks");
}
