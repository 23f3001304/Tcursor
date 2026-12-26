use super::{FramePose, FrameRenderer};
use crate::edit::model::EffectRegion;
use crate::export::fx::mask::privacy::privacy_at;
use crate::export::fx::mask::veil::apply_nv12;
use crate::export::gpu::frame::{FrameIn, Nv12, Outgoing, Pixels, Rendered};
use anyhow::Result;

pub struct Shot<'a> {
    pub screen: &'a [u8],
    pub held: Option<&'a [u8]>,
    pub latched: Option<&'a [u8]>,
    pub webcam: Option<&'a [u8]>,
}

fn veiled<'a>(
    buf: &'a mut Vec<u8>,
    src: &'a [u8],
    effects: &[EffectRegion],
    (sw, sh): (u32, u32),
    t: u32,
) -> &'a [u8] {
    let masks = privacy_at(effects, sw, sh, t);
    if masks.is_empty() {
        return src;
    }
    buf.clear();
    buf.extend_from_slice(src);
    apply_nv12(buf, sw, sh, &masks);
    buf
}

impl FrameRenderer {
    pub fn render_at(&mut self, pose: &FramePose, shot: Shot, want: Pixels) -> Result<Rendered> {
        let fx = self.fx_passes(pose);
        self.write_words(pose);
        self.draw_pointer(pose);
        let dims = (self.sw, self.sh);
        let [live, clip, span] = &mut self.veils;
        let screen = veiled(live, shot.screen, &self.effects, dims, pose.out_t);
        let clip = pose.clip_mix.zip(shot.latched).map(|(m, p)| Outgoing {
            px: veiled(clip, p, &self.effects, dims, m.prev_out_ms),
            shown: pose.scene.src,
            live: m.alpha,
        });
        let span = pose.mix.zip(shot.held).map(|(m, p)| Outgoing {
            px: veiled(span, p, &self.effects, dims, m.hold_ms),
            shown: m.prev_src,
            live: m.alpha,
        });
        let (w, h, matrix) = self.webcam;
        self.engine.render(
            &FrameIn {
                screen: Nv12 {
                    px: screen,
                    w: dims.0,
                    h: dims.1,
                    matrix: self.matrix,
                },
                clip,
                span,
                webcam: shot.webcam.map(|px| Nv12 { px, w, h, matrix }),
                cam: pose.cam,
                bg: &self.bg,
                bg_rev: self.bg_rev,
                scene: &pose.scene,
                fx: &fx,
                layers: [&self.words_layer, &self.pointer_layer],
            },
            want,
        )
    }
}
