use crate::export::scene::Panel;
use crate::export::types::RectF;
use fast_image_resize::images::Image;
use fast_image_resize::{PixelType, ResizeOptions, Resizer};

fn rrect_sd_px(tx: u32, ty: u32, pw: u32, ph: u32, r: f32) -> f32 {
    let (hw, hh) = (pw as f32 / 2.0, ph as f32 / 2.0);
    let qx = ((tx as f32 + 0.5) - hw).abs() - (hw - r);
    let qy = ((ty as f32 + 0.5) - hh).abs() - (hh - r);
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    qx.max(qy).min(0.0) + outside - r
}

pub fn draw_panel(
    dst: &mut [u8],
    dw: u32,
    dh: u32,
    src: &[u8],
    sw: u32,
    sh: u32,
    panel: Panel,
    shown: RectF,
) {
    if panel.alpha <= 0.0 {
        return;
    }
    let (pw, ph) = (panel.rect.w.round() as u32, panel.rect.h.round() as u32);
    if pw == 0 || ph == 0 {
        return;
    }
    let r = shown;
    let (cx, cy) = (r.x as f64, r.y as f64);
    let (cw, ch) = ((r.w as f64).max(1.0), (r.h as f64).max(1.0));
    let resized = resize_crop(src, sw, sh, cx, cy, cw, ch, pw, ph);
    let r = panel.radius.clamp(0.0, pw.min(ph) as f32 / 2.0);
    let a = panel.alpha.clamp(0.0, 1.0);
    let inner = if a >= 1.0 {
        let ins = (r.ceil() as u32).saturating_add(2);
        (pw > 2 * ins && ph > 2 * ins).then(|| (ins, ins, pw - ins, ph - ins))
    } else {
        None
    };
    let cov = move |tx: u32, ty: u32| {
        let d = rrect_sd_px(tx, ty, pw, ph, r);
        (0.5 - d).clamp(0.0, 1.0) * a
    };
    let ox = panel.rect.x.round() as i32;
    let oy = panel.rect.y.round() as i32;
    blit(dst, dw, dh, &resized, pw, ph, ox, oy, inner, cov);
    if panel.ring_px > 0.0 {
        blit_ring(
            dst,
            dw,
            dh,
            pw,
            ph,
            ox,
            oy,
            r,
            panel.ring_px,
            panel.ring_color,
            a,
        );
    }
}

pub fn resize_crop(
    src: &[u8],
    sw: u32,
    sh: u32,
    cx: f64,
    cy: f64,
    cw: f64,
    ch: f64,
    dst_w: u32,
    dst_h: u32,
) -> Vec<u8> {
    let src_img = Image::from_vec_u8(sw, sh, src.to_vec(), PixelType::U8x4)
        .expect("resize_crop: invalid src");
    let mut dst_img = Image::new(dst_w, dst_h, PixelType::U8x4);
    let mut r = Resizer::new();
    r.resize(
        &src_img,
        &mut dst_img,
        &ResizeOptions::new().crop(cx, cy, cw, ch),
    )
    .expect("resize_crop: resize failed");
    dst_img.into_vec()
}

fn blit(
    dst: &mut [u8],
    dst_w: u32,
    dst_h: u32,
    src: &[u8],
    src_w: u32,
    src_h: u32,
    ox: i32,
    oy: i32,
    opaque_inner: Option<(u32, u32, u32, u32)>,
    alpha: impl Fn(u32, u32) -> f32,
) {
    for ty in 0..src_h {
        for tx in 0..src_w {
            let inside = matches!(opaque_inner, Some((x0, y0, x1, y1)) if tx >= x0 && tx < x1 && ty >= y0 && ty < y1);
            let a = if inside { 1.0 } else { alpha(tx, ty) };
            if a <= 0.0 {
                continue;
            }
            let (dx, dy) = (ox + tx as i32, oy + ty as i32);
            if dx < 0 || dy < 0 || dx as u32 >= dst_w || dy as u32 >= dst_h {
                continue;
            }
            let (dx, dy) = (dx as u32, dy as u32);
            let si = ((ty * src_w + tx) * 4) as usize;
            let di = ((dy * dst_w + dx) * 4) as usize;
            if a >= 1.0 {
                dst[di..di + 4].copy_from_slice(&src[si..si + 4]);
            } else {
                for c in 0..4 {
                    dst[di + c] =
                        (src[si + c] as f32 * a + dst[di + c] as f32 * (1.0 - a)).round() as u8;
                }
            }
        }
    }
}

fn blit_ring(
    dst: &mut [u8],
    dw: u32,
    dh: u32,
    pw: u32,
    ph: u32,
    ox: i32,
    oy: i32,
    r: f32,
    ring_px: f32,
    ring_color: [u8; 3],
    a: f32,
) {
    let [rr, rg, rb] = ring_color;
    for ty in 0..ph {
        for tx in 0..pw {
            let d = rrect_sd_px(tx, ty, pw, ph, r);
            if d > 0.0 || d < -ring_px {
                continue;
            }
            let band = ((ring_px + d) / ring_px.max(1.0)).clamp(0.0, 1.0) * a;
            if band <= 0.0 {
                continue;
            }
            let (dx, dy) = (ox + tx as i32, oy + ty as i32);
            if dx < 0 || dy < 0 || dx as u32 >= dw || dy as u32 >= dh {
                continue;
            }
            let (dx, dy) = (dx as u32, dy as u32);
            let di = ((dy * dw + dx) * 4) as usize;
            dst[di] = (rb as f32 * band + dst[di] as f32 * (1.0 - band)).round() as u8;
            dst[di + 1] = (rg as f32 * band + dst[di + 1] as f32 * (1.0 - band)).round() as u8;
            dst[di + 2] = (rr as f32 * band + dst[di + 2] as f32 * (1.0 - band)).round() as u8;
        }
    }
}

#[cfg(test)]
#[path = "panel_tests.rs"]
mod tests;
