use crate::export::fx::mask::fx_masks::MaskDraw;
use crate::export::fx::mask::rrect_sd;

pub fn draw_masks(out: &mut [u8], ow: u32, oh: u32, masks: &[MaskDraw]) {
    for m in masks {
        if m.alpha > 0.0 {
            highlight(out, ow, oh, m);
        }
    }
}

fn cov(m: &MaskDraw, x: u32, y: u32) -> f32 {
    let sd = rrect_sd(x as f32 + 0.5, y as f32 + 0.5, m.mn, m.mx, m.r);
    (0.5 - sd / m.feather_px.max(1.0)).clamp(0.0, 1.0) * m.alpha
}

fn highlight(out: &mut [u8], ow: u32, oh: u32, m: &MaskDraw) {
    let d = (m.dim.clamp(0.0, 1.0) * m.alpha.clamp(0.0, 1.0)).clamp(0.0, 1.0);
    if d <= 0.0 {
        return;
    }
    for y in 0..oh {
        for x in 0..ow {
            let k = 1.0 - d * (1.0 - cov(m, x, y));
            if k >= 1.0 {
                continue;
            }
            let i = ((y * ow + x) * 4) as usize;
            for c in 0..3 {
                out[i + c] = (out[i + c] as f32 * k).round() as u8;
            }
        }
    }
}

#[cfg(test)]
#[path = "maskdraw_tests.rs"]
mod tests;
