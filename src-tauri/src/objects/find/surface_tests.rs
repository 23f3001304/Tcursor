use super::*;

const W: i32 = 1280;
const H: i32 = 720;

// A page with a card on it, the card with a button and some lines of words. All corners are round.
fn page() -> Vec<u8> {
    let shape = |x: f32, y: f32, [l, t, r, b, round]: [f32; 5]| {
        let (mx, my) = ((l + r) / 2.0, (t + b) / 2.0);
        let q = [
            (x - mx).abs() - (r - l) / 2.0 + round,
            (y - my).abs() - (b - t) / 2.0 + round,
        ];
        let far = q[0].max(0.0).hypot(q[1].max(0.0)) + q[0].max(q[1]).min(0.0) - round;
        (0.5 - far).clamp(0.0, 1.0)
    };
    let one = |i: i32| {
        let (x, y) = ((i % W) as f32 + 0.5, (i / W) as f32 + 0.5);
        let mut c = [240.0f32, 242.0, 246.0];
        let mut lay = |tone: [f32; 3], a: f32| (0..3).for_each(|k| c[k] += (tone[k] - c[k]) * a);
        lay([255.0, 255.0, 255.0], shape(x, y, CARD));
        lay([40.0, 96.0, 230.0], shape(x, y, BUTTON));
        for line in 0..5 {
            let top = 240.0 + line as f32 * 26.0;
            let words = (x as i32 / 7) % 4 != 0;
            let on = shape(x, y, [340.0, top, 640.0, top + 9.0, 0.0]);
            lay([60.0, 60.0, 70.0], if words { on } else { 0.0 });
        }
        c.map(|v| v.round() as u8)
    };
    (0..W * H).flat_map(one).collect()
}

const CARD: [f32; 5] = [301.0, 199.0, 803.0, 521.0, 18.0];
const BUTTON: [f32; 5] = [651.0, 453.0, 773.0, 493.0, 8.0];

fn at([x, y]: [f32; 2]) -> [f32; 5] {
    let px = page();
    let s = Sight {
        px: &px,
        w: W,
        h: H,
    };
    let r = s.under([x / W as f32, y / H as f32]).unwrap();
    let round = s.corners(r) * H as f32 / 1080.0;
    let (w, h) = (W as f32, H as f32);
    [
        r[0] * w,
        r[1] * h,
        (r[0] + r[2]) * w,
        (r[1] + r[3]) * h,
        round,
    ]
}

#[test]
fn a_click_finds_the_card_and_the_button_on_it_to_the_point() {
    for (click, want) in [([500.0, 220.0], CARD), ([700.0, 470.0], BUTTON)] {
        let got = at(click);
        for i in 0..4 {
            assert!((got[i] - want[i]).abs() < 0.6, "{got:?}, not {want:?}");
        }
        assert!((got[4] - want[4]).abs() < 3.0, "{got:?}, not {want:?}");
    }
}

#[test]
fn a_box_without_round_corners_has_none() {
    let mut px = vec![250; (W * H * 3) as usize];
    for y in 100..300 {
        for x in 200..600 {
            px[(y * W + x) as usize * 3] = 20;
        }
    }
    let s = Sight {
        px: &px,
        w: W,
        h: H,
    };
    let rect = [200.0 / 1280.0, 100.0 / 720.0, 400.0 / 1280.0, 200.0 / 720.0];
    assert_eq!(s.corners(rect), 0.0);
    let plain = [700.0 / 1280.0, 400.0 / 720.0, 0.1, 0.1];
    assert_eq!(s.corners(plain), 0.0, "there is no box");
}
