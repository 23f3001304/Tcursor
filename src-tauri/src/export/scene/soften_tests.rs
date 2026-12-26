use super::*;

fn picture(w: usize, h: usize, of: impl Fn(usize, usize) -> u8) -> Vec<u8> {
    (0..w * h)
        .flat_map(|i| {
            let v = of(i % w, i / w);
            [v, v, v, 255]
        })
        .collect()
}

fn mean(buf: &[u8], w: usize, x: usize) -> f32 {
    let h = buf.len() / 4 / w;
    let sum: u32 = (0..h).map(|y| buf[(y * w + x) * 4] as u32).sum();
    sum as f32 / h as f32
}

#[test]
fn a_flat_picture_stays_exactly_as_it_was() {
    let mut b = picture(37, 23, |_, _| 141);
    let was = b.clone();
    soften(&mut b, 37, 9);
    assert_eq!(b, was);
}

#[test]
fn an_edge_becomes_a_slope_that_never_turns_back() {
    let (w, h) = (160, 64);
    let mut b = picture(w, h, |x, _| if x < 80 { 0 } else { 255 });
    soften(&mut b, w, 20);
    let line: Vec<f32> = (0..w).map(|x| mean(&b, w, x)).collect();
    assert!(line.windows(2).all(|p| p[1] >= p[0] - 0.6), "{line:?}");
    assert!((line[80] - 127.5).abs() < 8.0, "{}", line[80]);
    assert!(line[50] < 4.0 && line[110] > 251.0);
    let steepest = line.windows(2).map(|p| p[1] - p[0]).fold(0.0, f32::max);
    assert!(steepest < 12.0, "a soft slope, not a box: {steepest}");
}

#[test]
fn it_softens_down_the_picture_as_much_as_across_it() {
    let n = 96;
    let (mut a, mut b) = (
        picture(n, n, |x, _| if x < 48 { 20 } else { 220 }),
        picture(n, n, |_, y| if y < 48 { 20 } else { 220 }),
    );
    soften(&mut a, n, 12);
    soften(&mut b, n, 12);
    for i in 0..n {
        let (across, down) = (a[(40 * n + i) * 4] as i32, b[(i * n + 40) * 4] as i32);
        assert!((across - down).abs() <= 1, "{i}: {across} {down}");
    }
}

#[test]
fn a_slow_ramp_keeps_the_values_between_two_levels() {
    let (w, h) = (256, 64);
    let mut b = picture(w, h, |x, _| 100 + (x / 64) as u8);
    soften(&mut b, w, 60);
    let between = mean(&b, w, 64);
    assert!((between - 100.5).abs() < 0.2, "{between}");
}
