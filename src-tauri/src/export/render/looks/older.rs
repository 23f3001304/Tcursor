use crate::export::fx::fx_state::{self, FxState};
use crate::export::gpu::engine::alone::{only_window, window_dims};
use crate::export::render::fx_step::Sight;
use crate::export::render::{FramePose, FrameRenderer};
use crate::export::types::{Camera, FramePoint};

impl FrameRenderer {
    // Clicks, spotlight and highlights as they lie on the window's own picture. Sizes that are fixed
    // in the finished frame, like the pointer's, shrink here by as much as the zoom enlarges them.
    pub(super) fn fx_on_window(&mut self, pose: &FramePose, stills: usize) -> Vec<FxState> {
        let dims = window_dims((self.sw, self.sh), stills);
        let (scene, cam) = only_window(&pose.scene, dims);
        let (r, zoom) = (pose.scene.screen.rect, pose.cam.scale.max(0.01));
        let (kx, ky) = (dims.0 as f32 / r.w.max(1.0), dims.1 as f32 / r.h.max(1.0));
        let cur = FramePoint {
            x: (pose.cur.x - r.x) * kx,
            y: (pose.cur.y - r.y) * ky,
        };
        let tall = (self.layout.out_h as f32 * ky / zoom).round().max(1.0);
        let lens_cam = Camera {
            cy: tall / 2.0,
            ..cam
        };
        let lens = self.lenses(
            pose,
            Sight {
                scene: &scene,
                cam: lens_cam,
                cur,
                dims: (dims.0, tall as u32),
                inset_w: self.inset_w() * kx,
            },
        );
        let sight = Sight {
            scene: &scene,
            cam,
            cur,
            dims,
            inset_w: 0.0,
        };
        let (mut built, masks) = self.built(pose, &sight, false);
        if let Some(spot) = built.as_mut().and_then(|b| b.spot.as_mut()) {
            spot.radius_frac /= zoom;
            spot.feather_frac /= zoom;
        }
        fx_state::passes(built, &self.settings.clickfx, lens, masks, None)
    }
}
