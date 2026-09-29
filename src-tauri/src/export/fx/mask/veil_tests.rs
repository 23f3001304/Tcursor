use super::*;

fn nv12(w: u32, h: u32, fy: impl Fn(u32, u32) -> u8, fuv: impl Fn(u32, u32) -> [u8; 2]) -> Vec<u8> {
    let mut v = vec![0u8; (w * h * 3 / 2) as usize];
    for y in 0..h {
        for x in 0..w {
            v[(y * w + x) as usize] = fy(x, y);
        }
    }
    for cy in 0..h / 2 {
        for cx in 0..w / 2 {
            let i = (w * h + cy * w + cx * 2) as usize;
            let [u, vv] = fuv(cx, cy);
            v[i] = u;
            v[i + 1] = vv;
        }
    }
    v
}

fn luma(buf: &[u8], w: u32, x: u32, y: u32) -> u8 {
    buf[(y * w + x) as usize]
}

fn chroma(buf: &[u8], w: u32, h: u32, cx: u32, cy: u32) -> [u8; 2] {
    let i = (w * h + cy * w + cx * 2) as usize;
    [buf[i], buf[i + 1]]
}

fn stripes(x: u32, _: u32) -> u8 {
    if x % 2 == 0 {
        16
    } else {
        235
    }
}

fn grey(_: u32, _: u32) -> [u8; 2] {
    [128, 128]
}

fn blur(mn: [f32; 2], mx: [f32; 2], amount_px: f32) -> PrivacyMask {
    PrivacyMask {
        mn,
        mx,
        r: 0.0,
        feather_px: 2.0,
        amount_px,
        pixelate: false,
    }
}

#[test]
fn a_blur_flattens_one_pixel_stripes_to_their_mean() {
    let (w, h) = (200u32, 120u32);
    let mut buf = nv12(w, h, stripes, grey);
    apply_nv12(&mut buf, w, h, &[blur([40.0, 30.0], [160.0, 90.0], 8.0)]);
    for y in 45..75 {
        for x in 60..140 {
            let v = luma(&buf, w, x, y) as i32;
            assert!(
                (v - 126).abs() <= 1,
                "({x}, {y}) is {v}: a stroke survived the blur"
            );
        }
    }
}

#[test]
fn a_wide_blur_still_flattens_stripes() {
    let (w, h) = (800u32, 200u32);
    let mut buf = nv12(w, h, stripes, grey);
    apply_nv12(&mut buf, w, h, &[blur([300.0, 50.0], [500.0, 150.0], 30.0)]);
    for x in 320..480 {
        let v = luma(&buf, w, x, 100) as i32;
        assert!((v - 126).abs() <= 1, "x {x} is {v}: a stroke survived");
    }
}

#[test]
fn a_wide_blur_is_smooth_not_blocky() {
    let (w, h) = (800u32, 200u32);
    let ramp = |x: u32, _: u32| x.saturating_sub(200).min(255) as u8;
    let mut buf = nv12(w, h, ramp, grey);
    apply_nv12(&mut buf, w, h, &[blur([300.0, 50.0], [500.0, 150.0], 30.0)]);
    for x in 300..365 {
        let (a, b) = (
            luma(&buf, w, x, 100) as i32,
            luma(&buf, w, x + 1, 100) as i32,
        );
        assert!(
            (0..=2).contains(&(b - a)) && (a - (x as i32 - 200)).abs() <= 2,
            "x {x}: {a} then {b}, the ramp is x - 200 and must stay smooth"
        );
    }
}

#[test]
fn the_whole_rect_is_covered_up_to_its_edge() {
    let (w, h) = (200u32, 120u32);
    let mut buf = nv12(w, h, stripes, grey);
    let mut m = blur([40.0, 30.0], [160.0, 90.0], 8.0);
    m.feather_px = 8.0;
    apply_nv12(&mut buf, w, h, &[m]);
    for y in 45..75 {
        for x in (40..44).chain(156..160) {
            let v = luma(&buf, w, x, y) as i32;
            assert!(
                (v - 126).abs() <= 1,
                "({x}, {y}) is {v}: the soft edge reached inside the rect"
            );
        }
    }
    let mut buf = nv12(w, h, stripes, grey);
    let mut corner = blur([0.0, 0.0], [60.0, 50.0], 8.0);
    corner.feather_px = 8.0;
    apply_nv12(&mut buf, w, h, &[corner]);
    for x in 0..6 {
        let (a, b) = (luma(&buf, w, x, 20) as i32, luma(&buf, w, x + 1, 20) as i32);
        assert!(
            (a - b).abs() <= 3,
            "x {x}: {a} next to {b}, a stripe survived at the frame edge"
        );
    }
}

#[test]
fn nothing_beyond_the_soft_edge_changes() {
    let (w, h) = (200u32, 120u32);
    let before = nv12(w, h, stripes, |cx, _| [(cx * 2) as u8, 90]);
    let mut buf = before.clone();
    apply_nv12(&mut buf, w, h, &[blur([40.0, 30.0], [160.0, 90.0], 8.0)]);
    for (x, y) in [
        (10, 60),
        (36, 60),
        (37, 60),
        (162, 60),
        (190, 60),
        (100, 10),
        (100, 27),
        (100, 92),
    ] {
        assert_eq!(
            luma(&buf, w, x, y),
            luma(&before, w, x, y),
            "luma at ({x}, {y}) is outside the mask"
        );
    }
    for (cx, cy) in [(5, 30), (17, 30), (18, 30), (81, 30), (50, 5)] {
        assert_eq!(
            chroma(&buf, w, h, cx, cy),
            chroma(&before, w, h, cx, cy),
            "chroma at ({cx}, {cy}) is outside the mask"
        );
    }
}

#[test]
fn a_blur_flattens_the_chroma_plane_too() {
    let (w, h) = (200u32, 120u32);
    let mut buf = nv12(
        w,
        h,
        |_, _| 128,
        |cx, _| [if cx % 2 == 0 { 60 } else { 200 }, 128],
    );
    apply_nv12(&mut buf, w, h, &[blur([40.0, 30.0], [160.0, 90.0], 8.0)]);
    for cy in 23..37 {
        for cx in 30..70 {
            let [u, v] = chroma(&buf, w, h, cx, cy);
            assert!(
                (u as i32 - 130).abs() <= 1 && v == 128,
                "chroma ({cx}, {cy}) is {u}, {v}: colour fringes survived"
            );
        }
    }
}

#[test]
fn pixelate_fills_each_cell_with_its_average_not_a_sample() {
    let (w, h) = (200u32, 120u32);
    let checker = |x: u32, y: u32| if (x + y) % 2 == 0 { 16 } else { 235 };
    let mut buf = nv12(w, h, checker, grey);
    let mut m = blur([40.0, 32.0], [160.0, 96.0], 8.0);
    m.pixelate = true;
    apply_nv12(&mut buf, w, h, &[m]);
    for y in 40..88 {
        for x in 48..152 {
            assert_eq!(
                luma(&buf, w, x, y),
                126,
                "({x}, {y}): an 8 px cell of a checker averages to 125.5"
            );
        }
    }
}

#[test]
fn pixel_cells_start_at_the_masks_corner() {
    let (w, h) = (200u32, 120u32);
    let mut buf = nv12(w, h, |x, _| x as u8, grey);
    let mut m = blur([43.0, 30.0], [160.0, 90.0], 10.0);
    m.pixelate = true;
    apply_nv12(&mut buf, w, h, &[m]);
    for (x, want) in [(45u32, 48u8), (52, 48), (53, 58), (62, 58), (63, 68)] {
        assert_eq!(
            luma(&buf, w, x, 60),
            want,
            "x {x}: cells are [43, 53), [53, 63), ... so the ramp averages per cell"
        );
    }
}

#[test]
fn a_zero_amount_blur_is_a_byte_identical_no_op() {
    let (w, h) = (64u32, 48u32);
    let before = nv12(w, h, stripes, |cx, cy| [(cx * 7) as u8, (cy * 5) as u8]);
    let mut buf = before.clone();
    apply_nv12(&mut buf, w, h, &[blur([8.0, 8.0], [56.0, 40.0], 0.0)]);
    assert_eq!(buf, before);
}

#[test]
fn a_pixel_is_never_averaged_over_an_empty_cell() {
    let (w, h) = (1920u32, 100u32);
    let mut buf = nv12(w, h, |_, _| 128, |_, _| [100, 150]);
    let mut m = blur([(987.0f32 / 1920.0) * 1920.0, 10.0], [1400.0, 90.0], 1.0);
    m.pixelate = true;
    apply_nv12(&mut buf, w, h, &[m]);
    for cy in 10..40 {
        for cx in 480..710 {
            assert_eq!(
                chroma(&buf, w, h, cx, cy),
                [100, 150],
                "chroma ({cx}, {cy})"
            );
        }
    }
}
