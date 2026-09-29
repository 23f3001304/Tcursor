use super::*;

fn frame(w: u32, h: u32, f: impl Fn(u32, u32) -> [u8; 3]) -> Vec<u8> {
    let mut v = vec![255u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let c = f(x, y);
            let i = ((y * w + x) * 4) as usize;
            v[i] = c[2];
            v[i + 1] = c[1];
            v[i + 2] = c[0];
        }
    }
    v
}

fn px(out: &[u8], w: u32, x: u32, y: u32) -> [u8; 3] {
    let i = ((y * w + x) * 4) as usize;
    [out[i + 2], out[i + 1], out[i]]
}

fn m() -> MaskDraw {
    MaskDraw {
        mn: [20.0, 20.0],
        mx: [80.0, 60.0],
        r: 0.0,
        feather_px: 1.0,
        dim: 0.6,
        alpha: 1.0,
    }
}

#[test]
fn highlight_darkens_the_outside_and_not_the_inside() {
    let (w, h) = (100u32, 80u32);
    let mut out = frame(w, h, |_, _| [200, 200, 200]);
    draw_masks(&mut out, w, h, &[m()]);
    assert_eq!(
        px(&out, w, 50, 40),
        [200, 200, 200],
        "inside keeps its brightness"
    );
    assert_eq!(
        px(&out, w, 5, 5),
        [80, 80, 80],
        "outside is multiplied by 1 - dim"
    );
}

#[test]
fn alpha_zero_is_a_byte_identical_no_op() {
    let (w, h) = (64u32, 64u32);
    let mut out = frame(w, h, |x, y| {
        [(x * 5 + y * 7) as u8, (x * 3) as u8, (y * 11) as u8]
    });
    let before = out.clone();
    let mut mask = m();
    mask.alpha = 0.0;
    draw_masks(&mut out, w, h, &[mask]);
    assert_eq!(out, before, "a highlight at alpha 0 touched the frame");
}
