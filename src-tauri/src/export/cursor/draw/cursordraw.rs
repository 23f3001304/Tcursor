use crate::export::cursor::draw::busy::BusyPose;
use crate::export::cursor::draw::sprite::CursorSprite;
use crate::export::cursor::draw::stamp::{Canvas, Clip, Stamp};
use crate::export::cursor::draw::trail::Trail;

pub fn bounce_scale(click_ms: &[u32], t_ms: u32, enabled: bool, intensity: f32) -> f32 {
    if !enabled {
        return 1.0;
    }
    let past = click_ms.partition_point(|&c| c <= t_ms);
    match past.checked_sub(1).map(|i| t_ms - click_ms[i]) {
        Some(dt) if dt <= 180 => 1.0 - 0.36 * intensity.clamp(0.0, 1.0) * (1.0 - dt as f32 / 180.0),
        _ => 1.0,
    }
}

pub fn cursor_px(size: f32, oh: u32, panel: f32) -> f32 {
    size.clamp(0.4, 3.0) * oh as f32 * 0.033 * panel
}

pub struct Look {
    pub size_px: f32,
    pub blur: f32,
    pub bounce: f32,
    pub pose: BusyPose,
    pub alpha: f32,
}

pub fn draw_cursor(out: &mut Canvas, spr: &CursorSprite, recent: &Trail, look: &Look, clip: Clip) {
    let Some(pos) = recent.head() else {
        return;
    };
    let k = (look.size_px * look.bounce / spr.canvas_h.max(1) as f32).max(0.0001);
    let still = |at, alpha| Stamp {
        at,
        scale: (k, k),
        angle_deg: 0.0,
        alpha,
    };
    for (at, alpha) in recent.smear(look.size_px, look.blur) {
        out.stamp(spr, still(at, alpha * look.alpha), clip);
    }
    let total = k * look.pose.scale;
    let posed = Stamp {
        scale: (total, total),
        angle_deg: look.pose.angle_deg,
        ..still(pos, look.alpha)
    };
    out.stamp(spr, posed, clip);
}

#[cfg(test)]
#[path = "cursordraw_tests.rs"]
mod tests;
