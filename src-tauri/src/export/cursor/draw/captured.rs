use std::collections::HashMap;

use crate::events::track::cursorlayer::CursorLayer;
use crate::export::cursor::draw::sprite::CursorSprite;
use crate::export::cursor::draw::stamp::{Canvas, Stamp};
use crate::export::cursor::pack::cursorset::frame_placement;
use crate::export::scene::Panel;
use crate::export::types::{Camera, FramePoint};
use crate::session::paths::ProjectPaths;
use crate::settings::cursor::CursorStyle;

pub fn draws_captured(style: CursorStyle, has_layer: bool) -> bool {
    style == CursorStyle::System && has_layer
}

pub fn content_scale(panel: f32, inset_w: f32, sw: u32) -> f32 {
    panel * inset_w / sw.max(1) as f32
}

pub struct CapturedCursors {
    sprites: HashMap<u32, CursorSprite>,
    layer: CursorLayer,
}

impl CapturedCursors {
    pub fn load(paths: &ProjectPaths) -> Option<Self> {
        let layer = CursorLayer::load(paths)?;
        let mut sprites = HashMap::new();
        for e in &layer.cursors {
            let bytes = std::fs::read(paths.cursor_dir().join(&e.file)).ok();
            if let Some(spr) = bytes.and_then(|b| sprite(&b, e.hx, e.hy)) {
                sprites.insert(e.id, spr);
            }
        }
        (!sprites.is_empty()).then_some(Self { sprites, layer })
    }

    pub fn sprite_at(&self, t_ms: u32) -> Option<&CursorSprite> {
        self.layer.id_at(t_ms).and_then(|id| self.sprites.get(&id))
    }

    pub fn draw(
        &self,
        out: &mut Canvas,
        cur: FramePoint,
        cam: Camera,
        screen: &Panel,
        inset_w: f32,
        sw: u32,
        ev_t: u32,
    ) {
        let place = frame_placement(cur, cam, out.w, out.h, screen, inset_w);
        let (Some(p), Some(spr)) = (place, self.sprite_at(ev_t)) else {
            return;
        };
        let k = content_scale(p.panel, inset_w, sw);
        let s = Stamp {
            at: p.pos,
            scale: (k, k),
            angle_deg: 0.0,
            alpha: p.alpha,
        };
        out.stamp(spr, s, p.clip);
    }
}

fn sprite(png: &[u8], hx: u32, hy: u32) -> Option<CursorSprite> {
    let (bgra, w, h) = crate::export::pipeline::pngio::bgra(png)?;
    let hot = (hx as f32 / w.max(1) as f32, hy as f32 / h.max(1) as f32);
    Some(CursorSprite::new(bgra, w, h, hot, h))
}

#[cfg(test)]
#[path = "captured_tests.rs"]
mod tests;
