use crate::export::gpu::frame::{cover_rect, FrameIn, Nv12};
use crate::export::types::RectF;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Uniforms {
    pub screen: [f32; 4],
    pub camera: [f32; 4],
    pub view: [f32; 4],
    pub size: [f32; 4],
    pub shape: [f32; 4],
    pub ring: [f32; 4],
    pub live: [f32; 4],
    pub span: [f32; 4],
    pub cam: [f32; 4],
    pub weight: [f32; 4],
    pub foot: [f32; 4],
    pub cam_foot: [f32; 4],
    pub screen_k: [f32; 4],
    pub cam_k: [f32; 4],
    pub light: [f32; 4],
}

fn corners(r: RectF, w: f32, h: f32) -> [f32; 4] {
    [r.x / w, r.y / h, (r.x + r.w) / w, (r.y + r.h) / h]
}

fn foot(shown: RectF, panel: RectF, zoom: f32) -> [f32; 2] {
    [
        shown.w / (panel.w * zoom).max(0.001),
        shown.h / (panel.h * zoom).max(0.001),
    ]
}

fn levels_down(foot: [f32; 2]) -> u32 {
    foot[0].max(foot[1]).max(1.0).log2().floor() as u32 + 1
}

impl Uniforms {
    pub fn of(f: &FrameIn, ow: u32, oh: u32) -> Self {
        let (w, h) = (ow as f32, oh as f32);
        let (s, c) = (&f.scene.screen, &f.scene.camera);
        let zoom = f.cam.scale.max(0.01);
        let (tw, th) = (f.screen.w.max(1) as f32, f.screen.h.max(1) as f32);
        let live_foot = foot(f.scene.src, s.rect, zoom);
        let span = f.span.map(|o| o.shown).unwrap_or(f.scene.src);
        let span_foot = foot(span, s.rect, zoom);
        let wc = f.webcam.unwrap_or(Nv12 {
            px: &[],
            w: 1,
            h: 1,
            matrix: Default::default(),
        });
        let crop = cover_rect((wc.w, wc.h), (c.rect.w, c.rect.h));
        let cam_foot = foot(crop, c.rect, 1.0);
        let [r, g, b] = c.ring_color.map(|v| v as f32 / 255.0);
        Self {
            screen: corners(s.rect, w, h),
            camera: corners(c.rect, w, h),
            view: [f.cam.cx / w, f.cam.cy / h, 1.0 / zoom, zoom],
            size: [s.rect.w, s.rect.h, c.rect.w, c.rect.h],
            shape: [
                s.radius,
                c.radius,
                s.alpha.clamp(0.0, 1.0),
                f.webcam.map_or(0.0, |_| c.alpha.clamp(0.0, 1.0)),
            ],
            ring: match c.ring_px > 0.0 {
                true => [c.ring_px, r, g, b],
                false => [0.0; 4],
            },
            live: corners(f.scene.src, tw, th),
            span: corners(span, tw, th),
            cam: corners(crop, wc.w as f32, wc.h as f32),
            weight: [
                f.clip.map_or(1.0, |o| o.live.clamp(0.0, 1.0)),
                f.span.map_or(1.0, |o| o.live.clamp(0.0, 1.0)),
                w,
                h,
            ],
            foot: [live_foot[0], live_foot[1], span_foot[0], span_foot[1]],
            cam_foot: [
                cam_foot[0],
                cam_foot[1],
                if f.looks.is_some() { 1.0 } else { 0.0 },
                0.0,
            ],
            screen_k: f.screen.matrix.decode(),
            cam_k: wc.matrix.decode(),
            light: [f.light[0], f.light[1], 0.0, 0.0],
        }
    }

    pub fn live_levels(&self) -> u32 {
        levels_down([self.foot[0], self.foot[1]])
    }

    pub fn span_levels(&self) -> u32 {
        levels_down([self.foot[2], self.foot[3]])
    }

    pub fn cam_levels(&self) -> u32 {
        levels_down([self.cam_foot[0], self.cam_foot[1]])
    }
}

#[cfg(test)]
#[path = "uniforms_tests.rs"]
mod tests;
