use super::Frame;
use crate::export::fx::glyph::{draw_run, font, run_width};
use fast_image_resize as fr;

// INVARIANT: no picture is wider or higher than this. The service that reads them takes no larger
// ones once a conversation holds more than twenty.
pub const LONG_EDGE: u32 = 1920;
const GAP: u32 = 8;
const LABEL: u32 = 28;
const LABEL_PX: f32 = 20.0;
const PAPER: [u8; 3] = [24, 24, 24];
const INK: [u8; 3] = [240, 240, 240];
const QUALITY: u8 = 80;

pub struct Cell {
    pub label: String,
    pub frame: Frame,
}

pub fn crop(f: &Frame, part: [f32; 4]) -> Frame {
    let at = |v: f32, n: u32| ((v.clamp(0.0, 1.0) * n as f32).round() as u32).min(n);
    let (x0, y0) = (at(part[0], f.w).min(f.w - 1), at(part[1], f.h).min(f.h - 1));
    let x1 = at(part[0] + part[2], f.w).max(x0 + 1);
    let y1 = at(part[1] + part[3], f.h).max(y0 + 1);
    let row = |y: u32| ((y * f.w + x0) * 4) as usize..((y * f.w + x1) * 4) as usize;
    Frame {
        w: x1 - x0,
        h: y1 - y0,
        px: (y0..y1).flat_map(|y| f.px[row(y)].to_vec()).collect(),
    }
}

pub(super) fn scaled(f: Frame, w: u32, h: u32) -> Result<Frame, String> {
    if (f.w, f.h) == (w, h) {
        return Ok(f);
    }
    let from = fr::images::Image::from_vec_u8(f.w, f.h, f.px, fr::PixelType::U8x4)
        .map_err(|e| e.to_string())?;
    let mut to = fr::images::Image::new(w, h, fr::PixelType::U8x4);
    fr::Resizer::new()
        .resize(&from, &mut to, None)
        .map_err(|e| e.to_string())?;
    Ok(Frame {
        w,
        h,
        px: to.into_vec(),
    })
}

fn columns(n: usize, wide: bool) -> u32 {
    match n {
        0 | 1 => 1,
        2 => 1 + u32::from(!wide),
        3 | 4 => 2,
        _ => 3,
    }
}

// Lays pictures of one size side by side, each with its label ABOVE it, and packs them as a JPEG.
// `strip` puts all of them in one row, for judging movement.
pub fn sheet(cells: Vec<Cell>, strip: bool) -> Result<Vec<u8>, String> {
    let first = &cells.first().ok_or("no pictures")?.frame;
    let shape = first.w as f32 / first.h.max(1) as f32;
    let n = cells.len() as u32;
    let cols = if strip && shape < 1.0 {
        n
    } else if strip {
        n.min(3)
    } else {
        columns(cells.len(), shape >= 1.0)
    };
    let rows = n.div_ceil(cols);
    let wide = (LONG_EDGE - GAP * (cols - 1)) / cols;
    let high = (LONG_EDGE - GAP * (rows - 1)) / rows - LABEL;
    let w = wide.min((high as f32 * shape) as u32).max(1);
    let h = ((w as f32 / shape) as u32).clamp(1, high);
    let (sw, sh) = (
        w * cols + GAP * (cols - 1),
        (h + LABEL) * rows + GAP * (rows - 1),
    );
    let mut out = Frame::flat(sw, sh, PAPER);
    let letters = font().ok_or("no letters")?;
    for (i, c) in cells.into_iter().enumerate() {
        let (cx, cy) = (
            i as u32 % cols * (w + GAP),
            i as u32 / cols * (h + LABEL + GAP),
        );
        let mut label = c.label;
        while run_width(&letters, LABEL_PX, &label) > w as f32 && label.pop().is_some() {}
        let (lx, ly) = (cx as f32 + 2.0, cy as f32 + 21.0);
        draw_run(
            &mut out.px,
            sw,
            sh,
            &letters,
            LABEL_PX,
            lx,
            ly,
            &label,
            INK,
            1.0,
            false,
        );
        let f = scaled(c.frame, w, h)?;
        for y in 0..h {
            let to = (((cy + LABEL + y) * sw + cx) * 4) as usize;
            let from = (y * w * 4) as usize;
            let len = (w * 4) as usize;
            out.px[to..to + len].copy_from_slice(&f.px[from..from + len]);
        }
    }
    jpeg(&out)
}

pub fn jpeg(f: &Frame) -> Result<Vec<u8>, String> {
    let mut jpg = Vec::new();
    let side = |v: u32| u16::try_from(v).map_err(|e| e.to_string());
    jpeg_encoder::Encoder::new(&mut jpg, QUALITY)
        .encode(&f.px, side(f.w)?, side(f.h)?, jpeg_encoder::ColorType::Bgra)
        .map_err(|e| e.to_string())?;
    Ok(jpg)
}

// The second picture as large as the first one: below it, or beside it when they stand upright.
pub fn under(a: Frame, b: Frame) -> Result<Frame, String> {
    let b = scaled(b, a.w, a.h)?;
    let (w, h) = (a.w, a.h);
    if w >= h {
        let px = [a.px, b.px].concat();
        return Ok(Frame { w, h: h * 2, px });
    }
    let rows =
        a.px.chunks((w * 4) as usize)
            .zip(b.px.chunks((w * 4) as usize));
    let px = rows.flat_map(|(a, b)| [a, b].concat()).collect();
    Ok(Frame { w: w * 2, h, px })
}

#[cfg(test)]
#[path = "sheet_tests.rs"]
mod tests;
