use super::{FramePose, FrameRenderer};
use crate::export::cursor::captured::draws_captured;
use crate::export::cursor::cursorset::{self, Shown};
use crate::export::cursor::stamp::Canvas;
use crate::export::fx::fx_lensbuild::{lenses_at, wants_lens, LensFrame};
use crate::export::fx::fx_state::{self, FxState};

impl FrameRenderer {
    pub(super) fn fx_passes(&mut self, pose: &FramePose) -> Vec<FxState> {
        let (ow, oh) = (self.layout.out_w, self.layout.out_h);
        let fx = &self.settings.clickfx;
        let built = fx
            .enabled
            .then(|| {
                fx_state::fx_state_at(
                    fx,
                    self.cursor.downs(),
                    &self.actions,
                    &self.effects,
                    &pose.scene,
                    pose.cam,
                    pose.cur,
                    &self.cursor.screen(),
                    self.has_webcam,
                    ow,
                    oh,
                    pose.out_t,
                    pose.ev_t,
                    &mut self.spot_sim,
                )
            })
            .flatten();
        let masks = crate::export::fx::fx_masks::masks_at(
            &self.effects,
            &pose.scene,
            pose.cam,
            crate::export::coordmap::full_src(self.sw, self.sh),
            ow,
            oh,
            pose.out_t,
            fx.spotlight_dim,
        );
        fx_state::passes(built, fx, self.lenses(pose), masks, self.grade)
    }

    fn captured_pointer(&self) -> bool {
        draws_captured(self.settings.cursor.style, self.captured.is_some())
    }

    fn inset_w(&self) -> f32 {
        crate::export::coordmap::inset_rect(self.sw, self.sh, &self.layout).2 as f32
    }

    fn lenses(&self, pose: &FramePose) -> Option<crate::export::fx::fx_lens::Lenses> {
        let c = &self.settings.cursor;
        let plain_os = c.plain_os(self.os_cursor_in_video);
        if self.captured_pointer() || !wants_lens(self.cprep.as_ref(), c, plain_os) {
            return None;
        }
        let info = self.cursor.screen();
        let f = LensFrame {
            cur: pose.cur,
            cam: pose.cam,
            ow: self.layout.out_w,
            oh: self.layout.out_h,
            screen: &pose.scene.screen,
            inset_w: self.inset_w(),
            info: &info,
            src: pose.scene.src,
            ev_t: pose.ev_t,
            out_t: pose.out_t,
            tilt_deg: self.cursor.tilt_deg(),
        };
        lenses_at(self.cprep.as_ref()?, c, f, plain_os)
    }

    pub(super) fn draw_pointer(&mut self, pose: &FramePose) {
        let (inset_w, captured) = (self.inset_w(), self.captured_pointer());
        let c = &self.settings.cursor;
        let shown = Shown {
            cur: pose.cur,
            cam: pose.cam,
            screen: &pose.scene.screen,
            inset_w,
            ev_t: pose.ev_t,
            out_t: pose.out_t,
            tilt_deg: self.cursor.tilt_deg(),
        };
        let mut now = Canvas::new(self.layout.out_w, self.layout.out_h);
        if captured {
            let src_w = pose.scene.src.w.max(1.0) as u32;
            if let Some(cc) = &self.captured {
                let (cur, cam) = (shown.cur, shown.cam);
                cc.draw(&mut now, cur, cam, shown.screen, inset_w, src_w, pose.ev_t);
            }
        } else if let Some(cp) = &mut self.cprep {
            let plain_os = c.plain_os(self.os_cursor_in_video);
            cursorset::draw(cp, &mut now, shown, c, plain_os);
        }
        if now != self.pointer {
            self.pointer_layer.paint(|px, _, _| now.paint(px));
            self.pointer = now;
        }
    }
}
