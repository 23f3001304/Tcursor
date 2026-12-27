mod panel;

use self::panel::{draw_panel, resize_crop};
use crate::export::color::{bgra_to_nv12, nv12_to_bgra};
use crate::export::coordmap::{crop, full_src};
use crate::export::fx::fx_state::FxRenderer;
use crate::export::fx::fxdraw::CpuFx;
use crate::export::gpu::frame::{cover_rect, FrameEngine, FrameIn, Pixels, Rendered};
use crate::export::render::screen_mix::blend_into;
use crate::export::scene::background::apply_dim;

pub struct CpuEngine {
    dims: (u32, u32),
    clip: Vec<u8>,
    span: Vec<u8>,
}

impl CpuEngine {
    pub fn new(ow: u32, oh: u32) -> Self {
        Self {
            dims: (ow, oh),
            clip: Vec::new(),
            span: Vec::new(),
        }
    }

    fn picture(&mut self, f: &FrameIn) -> Vec<u8> {
        let (w, h, shown) = (f.screen.w, f.screen.h, f.scene.src);
        let mut live = f.screen.px;
        if let Some(o) = f.clip {
            let from = o.shown;
            blend_into(&mut self.clip, live, o.px, w, h, from, shown, o.live);
            live = &self.clip;
        }
        if let Some(o) = f.span {
            let from = o.shown;
            blend_into(&mut self.span, live, o.px, w, h, from, shown, o.live);
            live = &self.span;
        }
        nv12_to_bgra(live, w, h, f.screen.matrix)
    }
}

fn untouched(f: &FrameIn, (ow, oh): (u32, u32)) -> bool {
    let (s, sc) = (&f.screen, &f.scene.screen);
    (s.w, s.h) == (ow, oh)
        && f.scene.src == full_src(s.w, s.h)
        && f.cam.scale <= 1.0001
        && f.scene.camera.alpha <= 0.0
        && sc.rect == full_src(ow, oh)
        && sc.alpha >= 0.999
        && sc.radius <= 0.1
        && sc.ring_px <= 0.1
}

impl FrameEngine for CpuEngine {
    fn render(&mut self, f: &FrameIn, want: Pixels) -> anyhow::Result<Rendered> {
        let (ow, oh) = self.dims;
        let (sw, sh) = (f.screen.w, f.screen.h);
        let mut screen = self.picture(f);
        apply_dim(&mut screen, 1.0 - f.light[0]);
        let mut out = if untouched(f, self.dims) {
            screen
        } else {
            let mut base = f.bg.to_vec();
            let (panel, src) = (f.scene.screen, f.scene.src);
            draw_panel(&mut base, ow, oh, &screen, sw, sh, panel, src);
            let (x, y, w, h) = crop(f.cam, ow, oh);
            resize_crop(
                &base, ow, oh, x as f64, y as f64, w as f64, h as f64, ow, oh,
            )
        };
        if let Some(wc) = f.webcam {
            let panel = f.scene.camera;
            let shown = cover_rect((wc.w, wc.h), (panel.rect.w, panel.rect.h));
            let mut px = nv12_to_bgra(wc.px, wc.w, wc.h, wc.matrix);
            apply_dim(&mut px, 1.0 - f.light[1]);
            draw_panel(&mut out, ow, oh, &px, wc.w, wc.h, panel, shown);
        }
        let after = f.looks.map_or(&[][..], |l| l.after);
        for state in f.fx.iter().chain(after) {
            CpuFx.apply(&mut out, ow, oh, state);
        }
        for layer in f.layers {
            layer.blend_onto(&mut out);
        }
        Ok(Rendered::Ready(match want {
            Pixels::Bgra => out,
            Pixels::Nv12 => bgra_to_nv12(&out, ow, oh),
        }))
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
