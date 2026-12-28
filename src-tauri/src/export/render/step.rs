use super::{FramePose, FrameRenderer};
use crate::export::camera::CameraSim;
use crate::export::coordmap::to_panel;
use crate::export::cursor::cursorset::frame_placement;
use crate::export::fx::fx_state;
use crate::export::scene::{posed_camera, shown_zoom};
use crate::export::types::FramePoint;

impl FrameRenderer {
    pub fn reset_camera(&mut self) {
        (self.sim, self.spot_sim) = (
            CameraSim::new(self.layout.out_w, self.layout.out_h),
            fx_state::SpotlightSim::new(),
        );
        self.snap_cursor();
    }

    pub fn snap_cursor(&mut self) {
        self.cursor.reset();
        self.looks.jump();
        self.trail.clear();
    }

    pub fn step_camera(&mut self, t_clip_abs: u64, t_out: u32, dt_ms: f32) -> FramePose {
        self.step_beside((t_clip_abs, t_out), dt_ms, false)
    }

    // The same for a frame that may be in a scene without a recording.
    fn step_beside(
        &mut self,
        (t_clip_abs, t_out): (u64, u32),
        dt_ms: f32,
        empty: bool,
    ) -> FramePose {
        let (there, leaves) = self.clip_mix.window(t_out, empty);
        let (ev_t, out_t) = (t_clip_abs.saturating_sub(self.events_ms) as u32, t_out);
        let smooth = self.cursor.at(ev_t, dt_ms);
        let fps = (1000.0 / dt_ms.max(0.001)).round().max(1.0) as u64;
        let (mut scene, mix, hold) = self.track.frame_at(out_t, fps);
        let (mix, hold) = (mix.filter(|_| !empty), hold.filter(|_| !empty));
        scene.screen.alpha *= there;
        let cur = to_panel(smooth, scene.src, scene.screen.rect);
        let (ow, oh) = (self.layout.out_w as f32, self.layout.out_h as f32);
        crate::export::scene::layout::anchor_frame(&self.regions, &scene, &mut self.frame_regions);
        let cam = self
            .sim
            .step(out_t, dt_ms, cur, &self.frame_regions, &self.cfg);
        let cam = shown_zoom(cam, scene.screen.alpha, ow, oh);
        scene.camera = posed_camera(
            &scene,
            &self.cam_moves,
            &self.regions,
            &self.settings.zoom,
            out_t,
            cam.scale,
            ow,
            oh,
        );
        scene.camera.alpha *= there;
        if let Some(p) = frame_placement(
            cur,
            cam,
            self.layout.out_w,
            self.layout.out_h,
            &scene.screen,
            self.inset_w(),
        ) {
            self.trail.reach(out_t, p.pos);
        }
        let clip_mix = self.clip_mix.at(out_t);
        let was = self.looks.was();
        let r = scene.screen.rect;
        let (w, h) = (r.w.max(1.0), r.h.max(1.0));
        let share = [(cur.x - r.x) / w, (cur.y - r.y) / h];
        let [x, y] = self.looks.step(share, (cam, cur), dt_ms);
        FramePose {
            ev_t,
            out_t,
            film_t: t_clip_abs.saturating_sub(self.video_start) as u32,
            scene,
            cur,
            cam,
            mix,
            hold,
            clip_mix,
            tilt_deg: self.cursor.tilt_deg(),
            trail: self.trail.clone(),
            follow: FramePoint {
                x: r.x + x * w,
                y: r.y + y * h,
            },
            was,
            dt_ms,
            cut: None,
            empty,
            leaves,
        }
    }

    pub fn walk_plan(
        &mut self,
        video_start: u64,
        fps: u64,
        plan: &[u64],
        last_j: usize,
        dt_ms: f32,
        mut f: impl FnMut(&mut FrameRenderer, usize, u64, &FramePose) -> bool,
    ) -> Option<FramePose> {
        let snaps = self.map.plan_boundaries(fps);
        self.clip_mix.resolve(&self.map, fps);
        self.place_clicks(video_start, fps, plan, &snaps);
        let ms = |k: u64| k * 1000 / fps;
        let spans = self.map.clip_spans(fps);
        let scene = |j: usize| {
            let own = spans.iter().rfind(|s| s.plan_start <= j);
            own.is_some_and(|s| s.scene)
        };
        let run_up = plan.first().filter(|_| !scene(0));
        for k in 0..run_up.copied().unwrap_or(0) {
            self.step_camera(video_start + ms(k), 0, dt_ms);
        }
        let (mut last, mut cut): (Option<FramePose>, _) = (None, None);
        let mut seen = 0;
        for (j, &k) in plan.iter().enumerate().take(last_j.saturating_add(1)) {
            if snaps.binary_search(&j).is_ok() {
                self.snap_cursor();
            }
            let empty = scene(j);
            // The pointer waits in a scene where the recording left it.
            seen = if empty { seen } else { k };
            let at = (video_start + ms(seen), ms(j as u64) as u32);
            let mut pose = self.step_beside(at, dt_ms, empty);
            cut = self.looks.leaves(pose.out_t, last.as_ref(), cut);
            pose.cut = cut.clone();
            let go = f(self, j, k, &pose);
            last = Some(pose);
            if !go {
                break;
            }
        }
        last
    }
}
