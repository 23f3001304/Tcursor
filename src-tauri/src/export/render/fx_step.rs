use super::{FramePose, FrameRenderer};
use crate::export::cursor::captured::draws_captured;
use crate::export::cursor::cursorset::{self, Shown};
use crate::export::cursor::stamp::Canvas;
use crate::export::fx::fx_lensbuild::{lenses_at, wants_lens, LensFrame};
use crate::export::fx::fx_masks::{masks_at, MaskDraw};
use crate::export::fx::fx_state::{self, FxState};
use crate::export::fx::lens::Lenses;
use crate::export::scene::Scene;
use crate::export::types::{Camera, FramePoint};

// Where the window is and how it is seen, in the picture the effects are drawn on.
pub(super) struct Sight<'a> {
    pub scene: &'a Scene,
    pub cam: Camera,
    pub cur: FramePoint,
    pub dims: (u32, u32),
    pub inset_w: f32,
}

impl FrameRenderer {
    // The clip's own effects, and apart from them the grade when looks come in between.
    pub(super) fn fx_passes(
        &mut self,
        pose: &FramePose,
        looks: bool,
    ) -> (Vec<FxState>, Vec<FxState>) {
        let sight = Sight {
            scene: &pose.scene,
            cam: pose.cam,
            cur: pose.cur,
            dims: (self.layout.out_w, self.layout.out_h),
            inset_w: self.inset_w(),
        };
        let (built, masks) = self.built(pose, &sight, self.has_webcam && !looks);
        let lens = self.lenses(pose, sight);
        let (fx, grade) = (&self.settings.clickfx, self.grade);
        match looks {
            false => (fx_state::passes(built, fx, lens, masks, grade), Vec::new()),
            true => (
                fx_state::passes(built, fx, lens, masks, None),
                fx_state::passes(None, fx, None, Vec::new(), grade),
            ),
        }
    }

    pub(super) fn built(
        &mut self,
        pose: &FramePose,
        s: &Sight,
        webcam: bool,
    ) -> (Option<FxState>, Vec<MaskDraw>) {
        let (fx, (ow, oh)) = (&self.settings.clickfx, s.dims);
        let built = fx
            .enabled
            .then(|| {
                fx_state::fx_state_at(
                    fx,
                    self.cursor.downs(),
                    &self.actions,
                    &self.effects,
                    s.scene,
                    s.cam,
                    s.cur,
                    &self.cursor.screen(),
                    webcam,
                    ow,
                    oh,
                    pose.out_t,
                    pose.ev_t,
                    &mut self.spot_sim,
                )
            })
            .flatten();
        let masks = masks_at(
            &self.effects,
            s.scene,
            s.cam,
            crate::export::coordmap::full_src(self.sw, self.sh),
            ow,
            oh,
            pose.out_t,
            fx.spotlight_dim,
        );
        (built, masks)
    }

    fn captured_pointer(&self) -> bool {
        draws_captured(self.settings.cursor.style, self.captured.is_some())
    }

    pub(super) fn inset_w(&self) -> f32 {
        crate::export::coordmap::inset_rect(self.sw, self.sh, &self.layout).2 as f32
    }

    pub(super) fn lenses(&self, pose: &FramePose, s: Sight) -> Option<Lenses> {
        let c = &self.settings.cursor;
        let plain_os = c.plain_os(self.os_cursor_in_video);
        if self.captured_pointer() || !wants_lens(self.cprep.as_ref(), c, plain_os) {
            return None;
        }
        let info = self.cursor.screen();
        let f = LensFrame {
            cur: s.cur,
            cam: s.cam,
            ow: s.dims.0,
            oh: s.dims.1,
            screen: &s.scene.screen,
            inset_w: s.inset_w,
            info: &info,
            src: pose.scene.src,
            ev_t: pose.ev_t,
            out_t: pose.out_t,
            tilt_deg: pose.tilt_deg,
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
            tilt_deg: pose.tilt_deg,
            trail: &pose.trail,
        };
        let mut now = Canvas::new(self.layout.out_w, self.layout.out_h);
        if captured {
            let src_w = pose.scene.src.w.max(1.0) as u32;
            if let Some(cc) = &self.captured {
                let (cur, cam) = (shown.cur, shown.cam);
                cc.draw(&mut now, cur, cam, shown.screen, inset_w, src_w, pose.ev_t);
            }
        } else if let Some(cp) = &self.cprep {
            let plain_os = c.plain_os(self.os_cursor_in_video);
            cursorset::draw(cp, &mut now, shown, c, plain_os);
        }
        if now != self.pointer {
            self.pointer_layer.paint(|px, _, _| now.paint(px));
            self.pointer = now;
        }
    }
}
