use crate::events::track::cursortype::CursorType;
use crate::export::cursor::draw::cursordraw::{bounce_scale, cursor_px};
use crate::export::cursor::draw::face::face;
use crate::export::cursor::draw::sprite::CursorSprite;
use crate::export::cursor::draw::stamp::{Canvas, Clip, Stamp};
use crate::export::cursor::draw::trail::Trail;
use crate::export::cursor::pack::cursorset::CursorPrep;
use crate::settings::cursor::CursorSettings;

pub fn sprite_box(spr: &CursorSprite, pos: (f32, f32), size_px: f32, bounce: f32) -> [f32; 4] {
    let scale = (size_px * bounce / spr.canvas_h.max(1) as f32).max(0.0001);
    let (w, h) = (spr.w as f32 * scale, spr.h as f32 * scale);
    [pos.0 - spr.hot.0 * w, pos.1 - spr.hot.1 * h, w, h]
}

pub fn lerp_box(a: [f32; 4], b: [f32; 4], m: f32) -> [f32; 4] {
    let t = m.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        a[3] + (b[3] - a[3]) * t,
    ]
}

pub fn morph_box(
    prev: &CursorSprite,
    cur: &CursorSprite,
    m: f32,
    pos: (f32, f32),
    size_px: f32,
    bounce: f32,
) -> [f32; 4] {
    let b = sprite_box(cur, pos, size_px, bounce);
    if m >= 1.0 {
        return b;
    }
    lerp_box(sprite_box(prev, pos, size_px, bounce), b, m)
}

fn in_box(spr: &CursorSprite, dest: [f32; 4], alpha: f32, angle_deg: f32) -> Stamp {
    Stamp {
        at: (dest[0] + spr.hot.0 * dest[2], dest[1] + spr.hot.1 * dest[3]),
        scale: (dest[2] / spr.w.max(1) as f32, dest[3] / spr.h.max(1) as f32),
        angle_deg,
        alpha,
    }
}

pub struct GlassPose<'a> {
    pub prev: CursorType,
    pub kind: CursorType,
    pub morph: f32,
    pub angle_deg: f32,
    pub panel: f32,
    pub alpha: f32,
    pub trail: &'a Trail,
    pub out_t: u32,
}

pub fn draw_glass(
    cp: &CursorPrep,
    out: &mut Canvas,
    pos: (f32, f32),
    g: GlassPose,
    clip: Clip,
    ev_t: u32,
    c: &CursorSettings,
) {
    let of = |kind| face(cp, kind, g.out_t).map(|f| f.spr);
    let (Some(cur), Some(prev)) = (of(g.kind), of(g.prev)) else {
        return;
    };
    let bounce = bounce_scale(&cp.click_ms, ev_t, c.click_bounce, c.bounce_intensity);
    let size_px = cursor_px(c.size, out.h, g.panel);
    let dest = morph_box(prev, cur, g.morph, pos, size_px, bounce);
    for (at, a) in g.trail.smear(size_px, c.motion_blur) {
        let moved = [
            dest[0] + at.0 - pos.0,
            dest[1] + at.1 - pos.1,
            dest[2],
            dest[3],
        ];
        out.stamp(cur, in_box(cur, moved, a * g.alpha, 0.0), clip);
    }
    let fading = g.alpha * (1.0 - g.morph);
    out.stamp(prev, in_box(prev, dest, fading, g.angle_deg), clip);
    out.stamp(cur, in_box(cur, dest, g.alpha * g.morph, g.angle_deg), clip);
}

#[cfg(test)]
#[path = "cursormorph_tests.rs"]
mod tests;
