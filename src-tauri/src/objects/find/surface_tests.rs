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

const NAV: [f32; 4] = [0.0, 0.0, 0.2, 1.0];
const WINDOW: [f32; 4] = [0.3, 0.1, 0.5, 0.6];

#[test]
fn the_foot_of_a_card_is_the_card() {
    let foot = [0.3, 0.6, 0.5, 0.1];
    let all = [NAV, WINDOW, foot, [0.0, 0.0, 1.0, 1.0]];
    assert_eq!(under(&all, [0.4, 0.65]), Some(WINDOW));
    assert_eq!(under(&all, [0.1, 0.5]), Some(NAV));
    assert_eq!(under(&all, [0.9, 0.9]), None, "the page itself");
}

#[test]
fn a_row_of_a_list_is_a_thing_of_its_own() {
    let row = |n: usize| [0.3, 0.1 + 0.2 * n as f32, 0.5, 0.2];
    let all = [WINDOW, row(0), row(1), row(2)];
    assert_eq!(under(&all, [0.4, 0.15]), Some(row(0)));
    assert!(is_row(&all, row(2)) && !is_row(&all, WINDOW));
}

// Two windows, a list and a button on a plain ground. `noise` is how rough all of it is.
fn desk(noise: i32) -> Vec<u8> {
    let boxes: [([i32; 4], u8); 7] = [
        ([200, 100, 500, 40], 60),
        ([200, 140, 500, 300], 30),
        ([760, 100, 400, 120], 250),
        ([760, 240, 400, 60], 210),
        ([760, 320, 400, 60], 210),
        ([760, 400, 400, 60], 210),
        ([760, 520, 160, 70], 40),
    ];
    let one = |i: i32| {
        let (x, y) = (i % W, i / W);
        let on = |b: &&([i32; 4], u8)| {
            let [l, t, w, h] = b.0;
            (l..l + w).contains(&x) && (t..t + h).contains(&y)
        };
        let tone = boxes.iter().find(on).map_or(150, |b| b.1) as i32;
        [(tone + (x * 7 + y * 13) % 17 * noise / 8).min(255) as u8; 3]
    };
    (0..W * H).flat_map(one).collect()
}

#[test]
fn only_a_page_has_surfaces_to_click_on() {
    let sight = |px| Sight { px, w: W, h: H };
    let at = |x: f32, y: f32| [x / W as f32, y / H as f32];
    let (plain, rough) = (desk(0), desk(8));
    let s = sight(&plain);
    assert!(s.is_page() && !sight(&rough).is_page());
    assert_eq!(sight(&rough).on_page(at(840.0, 550.0)), None);
    let px = |r: Option<[f32; 4]>| {
        let [x, y, w, h] = r.unwrap();
        [x * 1280.0, y * 720.0, w * 1280.0, h * 720.0].map(|v| v.round() as i32)
    };
    assert_eq!(px(s.on_page(at(840.0, 550.0))), [760, 520, 160, 70]);
    assert_eq!(px(s.on_page(at(900.0, 350.0))), [760, 320, 400, 60]);
    assert_eq!(
        px(s.on_page(at(400.0, 300.0))),
        [200, 100, 500, 340],
        "with its head"
    );
}
