use super::screen_mix;
use super::{FramePose, FrameRenderer};
use crate::edit::model::EffectRegion;
use crate::export::coordmap::inset_rect;
use crate::export::fx::mask::privacy::privacy_at;
use crate::export::fx::mask::veil::apply_nv12;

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
    pub fn composite_at(
        &mut self,
        pose: &FramePose,
        screen: &[u8],
        held: Option<&[u8]>,
        latched: Option<&[u8]>,
        webcam: Option<(&[u8], u32, u32)>,
        out: &mut Vec<u8>,
    ) {
        let (ow, oh) = (self.layout.out_w, self.layout.out_h);
        let dims = (self.sw, self.sh);
        let cur = veiled(&mut self.mask_buf, screen, &self.effects, dims, pose.out_t);
        let cur = match (pose.clip_mix, latched) {
            (Some(m), Some(p)) => {
                let p = veiled(&mut self.prev_buf, p, &self.effects, dims, m.prev_out_ms);
                let src = pose.scene.src;
                screen_mix::blend_into(
                    &mut self.clip_buf,
                    cur,
                    p,
                    dims.0,
                    dims.1,
                    src,
                    src,
                    m.alpha,
                );
                &self.clip_buf[..]
            }
            _ => cur,
        };
        let screen = match (pose.mix, held) {
            (Some(m), Some(p)) => {
                let p = veiled(&mut self.prev_buf, p, &self.effects, dims, m.hold_ms);
                let (from, to) = (m.prev_src, pose.scene.src);
                screen_mix::blend_into(
                    &mut self.mix_buf,
                    cur,
                    p,
                    dims.0,
                    dims.1,
                    from,
                    to,
                    m.alpha,
                );
                &self.mix_buf[..]
            }
            _ => cur,
        };
        self.compositor.composite_into(
            screen,
            self.sw,
            self.sh,
            webcam,
            pose.cam,
            &self.bg,
            &self.layout,
            &pose.scene,
            out,
        );
        let inset_w = inset_rect(self.sw, self.sh, &self.layout).2 as f32;
        let sc = &pose.scene.screen;
        let captured = crate::export::cursor::captured::draws_captured(
            self.settings.cursor.style,
            self.captured.is_some(),
        );
        let lens = (!captured)
            .then(|| self.lenses(pose, ow, oh, sc, inset_w))
            .flatten();
        self.fx_pass(pose, out, ow, oh, lens);
        if captured {
            let src_w = pose.scene.src.w.max(1.0) as u32;
            if let Some(cc) = &self.captured {
                cc.draw(
                    out, ow, oh, pose.cur, pose.cam, sc, inset_w, src_w, pose.ev_t,
                );
            }
        } else if let Some(cp) = &mut self.cprep {
            crate::export::cursor::cursorset::draw(
                cp,
                out,
                ow,
                oh,
                pose.cur,
                pose.cam,
                sc,
                inset_w,
                pose.ev_t,
                pose.out_t,
                &self.settings.cursor,
                self.os_cursor_in_video,
                self.cursor.tilt_deg(),
            );
        }
    }

    fn lenses(
        &self,
        pose: &FramePose,
        ow: u32,
        oh: u32,
        sc: &crate::export::scene::Panel,
        inset_w: f32,
    ) -> Option<crate::export::fx::fx_lens::Lenses> {
        use crate::export::fx::fx_lensbuild::{lenses_at, wants_lens, LensFrame};
        let c = &self.settings.cursor;
        let plain_os = c.plain_os(self.os_cursor_in_video);
        if !wants_lens(self.cprep.as_ref(), c, plain_os) {
            return None;
        }
        let info = self.cursor.screen();
        let f = LensFrame {
            cur: pose.cur,
            cam: pose.cam,
            ow,
            oh,
            screen: sc,
            inset_w,
            info: &info,
            src: pose.scene.src,
            ev_t: pose.ev_t,
            out_t: pose.out_t,
            tilt_deg: self.cursor.tilt_deg(),
        };
        lenses_at(self.cprep.as_ref()?, c, f, plain_os)
    }
}
