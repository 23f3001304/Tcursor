use super::super::{FramePose, FrameRenderer, Shot, OUT_FPS};
use crate::export::looks::made::time::memory::frames;
use crate::export::looks::plan::live::live_at;

impl FrameRenderer {
    // The frames that effects look back at from this moment, in their order. The export has drawn them on its way;
    // somebody who begins here has to draw them first.
    pub fn looks_back_at(&self, out_ms: u32) -> Vec<usize> {
        let live = live_at(&self.looks.list, out_ms, self.map.out_dur_ms());
        let all = live.iter().filter_map(|l| {
            let start = if l.look.whole { 0 } else { l.look.start_ms };
            let made = l.look.made.as_deref()?;
            Some(frames(made, start, out_ms, OUT_FPS))
        });
        let mut all: Vec<usize> = all.flatten().collect();
        all.sort_unstable();
        all.dedup();
        all
    }

    pub fn glance(&mut self, pose: &FramePose, shot: Shot) -> anyhow::Result<()> {
        self.with_frame(pose, shot, false, |e, f| e.glance(f))
    }

    pub fn forget_pasts(&mut self) {
        self.engine.forget_pasts();
    }
}
