pub mod back;
pub mod older;
pub mod shapes;
pub mod spots;
pub mod stills;

use super::{FramePose, FrameRenderer, Shot};
use crate::edit::look::Look;
use crate::export::fx::caption::captionlayout;
use crate::export::fx::fx_state::FxState;
use crate::export::gpu::frame::{ShapeIn, Still};
use crate::export::looks::made::time::flash::Guard;
use crate::export::looks::plan::clicks::{on_output, Click};
use crate::export::looks::plan::live::{cut_at, live_at};
use crate::export::looks::plan::told::Moment;
use crate::export::looks::plan::{plan, Plan};
use crate::export::types::{Camera, FramePoint};
use std::sync::Arc;

pub const SPOKEN: &str = "spoken-words";
const FOLLOW_MS: f32 = 220.0;

// The frame a change-over leaves. There is none when the video starts with one.
#[derive(Clone)]
pub struct Leaves {
    pub start_ms: u32,
    pub pose: Option<Arc<FramePose>>,
}

// Everything the looks need to know that lives longer than one frame.
#[derive(Default)]
pub struct LookState {
    pub list: Vec<Look>,
    pub clicks: Vec<Click>,
    pretend: Option<Click>,
    // How far away in the film a change-over that is only tried on finds the clip it leaves.
    apart_ms: u32,
    pub stills: stills::Stills,
    pub shapes: shapes::Shapes,
    rev: u64,
    held: Option<(u64, u32)>,
    follow: Option<[f32; 2]>,
    was: Option<(Camera, FramePoint)>,
    // Every flash of the film, worked out again when the looks or the length of the film change.
    guard: Option<(u32, Guard)>,
}

// What one frame needs from the looks, worked out before the graphics card is asked.
pub(super) struct Ready {
    pub plan: Plan,
    pub on_window: Vec<FxState>,
    pub stills: Vec<Still>,
    pub shapes: Vec<Option<ShapeIn>>,
    pub cuts: Vec<Option<ShapeIn>>,
}

impl LookState {
    pub fn new(list: Vec<Look>) -> LookState {
        LookState {
            list,
            ..LookState::default()
        }
    }

    pub fn change(&mut self, list: Vec<Look>) {
        self.list = list;
        self.guard = None;
        self.rev += 1;
        self.stills.changed(self.rev);
    }

    // A look that is not in the project, with a click of its own. A change-over leaves another moment, half the
    // film away: between two pictures that look the same nobody would see it.
    pub fn try_on(&mut self, look: Look, click: Option<Click>, all_ms: u32) {
        self.change(vec![look]);
        self.pretend = click;
        self.apart_ms = all_ms / 2;
    }

    // The pointer jumps here, so nothing may glide or smear across.
    pub fn jump(&mut self) {
        (self.follow, self.was) = (None, None);
    }

    // The pointer as a slow follower sees it, as a share of the panel, and the view one frame ago.
    pub(super) fn step(
        &mut self,
        at: [f32; 2],
        view: (Camera, FramePoint),
        dt_ms: f32,
    ) -> [f32; 2] {
        let k = 1.0 - (-dt_ms / FOLLOW_MS).exp();
        let from = self.follow.unwrap_or(at);
        let now = [0, 1].map(|i| from[i] + (at[i] - from[i]) * k);
        self.follow = Some(now);
        self.was = Some(view);
        now
    }

    pub(super) fn was(&self) -> Option<(Camera, FramePoint)> {
        self.was
    }

    pub fn leaves(
        &self,
        out_ms: u32,
        last: Option<&FramePose>,
        had: Option<Leaves>,
    ) -> Option<Leaves> {
        let start_ms = cut_at(&self.list, out_ms)?.look.start_ms;
        let same = had.filter(|h| h.start_ms == start_ms);
        same.or_else(|| {
            // Without its own `cut`: frames would otherwise hold on to each other in a long chain.
            let pose = last.map(|p| {
                let out_t = match self.apart_ms {
                    0 => p.out_t,
                    half => (p.out_t + half) % (half * 2),
                };
                Arc::new(FramePose {
                    cut: None,
                    out_t,
                    ..p.clone()
                })
            });
            Some(Leaves { start_ms, pose })
        })
    }
}

impl FrameRenderer {
    pub(crate) fn try_on(&mut self, look: Look, click_ms: Option<u32>) {
        let at = FramePoint {
            x: self.sw as f32 * 0.54,
            y: self.sh as f32 * 0.5,
        };
        let click = click_ms.map(|out_ms| Click { out_ms, at });
        let all_ms = self.map.out_dur_ms();
        self.looks.try_on(look, click, all_ms);
    }

    // `plan` is the whole video, frame by frame: clicks are placed on it once per walk.
    pub(super) fn place_clicks(
        &mut self,
        video_start: u64,
        fps: u64,
        plan: &[u64],
        breaks: &[usize],
    ) {
        if self.looks.list.is_empty() {
            return;
        }
        if let Some(click) = self.looks.pretend {
            self.looks.clicks = vec![click];
            return;
        }
        let (w, h) = (self.sw as f32, self.sh as f32);
        let track = self.click_track(video_start).into_iter();
        let clicks: Vec<(u32, FramePoint)> = track
            .map(|(ms, x, y)| (ms, FramePoint { x: x * w, y: y * h }))
            .collect();
        self.looks.clicks = on_output(plan, breaks, fps, &clicks);
    }

    pub(super) fn spoken_at(&self, out_ms: u32) -> bool {
        let live = live_at(&self.looks.list, out_ms, self.map.out_dur_ms());
        live.iter().any(|l| l.look.look == SPOKEN)
    }

    pub(super) fn ready(&mut self, pose: &FramePose, webcam: bool, before: bool) -> Option<Ready> {
        if self.looks.list.is_empty() {
            return None;
        }
        self.looks.shapes.renew();
        let (out, all_ms) = (
            (self.layout.out_w, self.layout.out_h),
            self.map.out_dur_ms(),
        );
        if self.looks.guard.as_ref().is_none_or(|g| g.0 != all_ms) {
            let guard = Guard::of(&self.looks.list, all_ms, out.0 as f32 / out.1 as f32);
            self.looks.guard = Some((all_ms, guard));
        }
        let moment = Moment {
            out,
            out_ms: pose.out_t,
            all_ms,
            scene: &pose.scene,
            cam: pose.cam,
            cur: pose.cur,
            follow: pose.follow,
            was: pose.was,
            dt: pose.dt_ms / 1000.0,
            screen: (self.sw, self.sh),
            clicks: &self.looks.clicks,
            captions: &self.captions,
            lines: captionlayout::room(&self.settings.captions),
            webcam: webcam && pose.scene.camera.alpha > 0.001,
            face: webcam.then_some((self.webcam.0, self.webcam.1)),
            known: self.looks.shapes.known(),
            guard: &self.looks.guard.as_ref().expect("made above").1,
        };
        let plan = plan(&moment, &self.looks.list, before)?;
        let stills = self.stills_of(&plan.stills);
        let film = (!pose.empty).then_some(pose.film_t);
        let shapes = self.shapes_of(&plan.shapes, film);
        let cuts = self.cuts_of(&plan.cuts, film);
        let on_window = match plan.window {
            true => self.fx_on_window(pose, stills.len()),
            false => Vec::new(),
        };
        Some(Ready {
            plan,
            on_window,
            stills,
            shapes,
            cuts,
        })
    }

    pub fn holds(&self, cut: &Leaves) -> bool {
        self.looks.held == Some((self.looks.rev, cut.start_ms))
    }

    // Draws the picture a change-over leaves and keeps it on the graphics card. `now` is the first
    // frame of the change-over: a video that starts with one starts from the bare wallpaper.
    pub fn hold(&mut self, cut: &Leaves, now: &FramePose, shot: Shot) -> anyhow::Result<()> {
        let bare = || {
            let mut p = now.clone();
            p.scene.screen.alpha = 0.0;
            p.scene.camera.alpha = 0.0;
            Arc::new(p)
        };
        let pose = cut.pose.clone().unwrap_or_else(bare);
        self.with_frame(&pose, shot, true, |e, f| e.hold(f))?;
        self.looks.held = Some((self.looks.rev, cut.start_ms));
        Ok(())
    }
}

#[cfg(test)]
#[path = "looks_tests.rs"]
mod tests;
