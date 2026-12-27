use crate::ai::director::draft::workspace::Workspace;
use crate::ai::plan::ops::space::free;
use crate::ai::screen::shots::advice::{camera, Happening};
use crate::ai::screen::shots::framing::CLOSEST;
use crate::edit::model::{Zoom, ZoomTarget};

// Each click takes about a third of a second to look at.
const MOST_CLICKS: usize = 80;
const MOVE_MS: (u32, u32) = (900, 800);
const CURVE: &str = "cubic(0.55,0,0.1,1)";
const SHORTEST_MS: u32 = 1_600;

impl Workspace {
    // Zooms for the whole recording without any AI: close on what a click hits and changes, wide where the
    // page changes. `None` when the recording cannot be looked at, or has too many clicks for it.
    pub fn quiet_zooms(&mut self) -> Option<Vec<Zoom>> {
        let clicks = self.take.clicks();
        if clicks.is_empty() || clicks.len() > MOST_CLICKS {
            return None;
        }
        let all: Vec<Happening> = (0..clicks.len())
            .filter_map(|i| self.happening(i))
            .collect();
        if all.iter().all(|h| h.on.is_none() && h.changed.is_empty()) {
            return None;
        }
        let window = self.window(all[0].at);
        let taken: Vec<(u32, u32)> = self
            .draft
            .zooms
            .iter()
            .map(|z| (z.start_ms, z.end_ms))
            .collect();
        let mut out: Vec<Zoom> = Vec::new();
        for s in camera(&all, &window, self.take.dur_ms) {
            let room = free(s.from, s.to, &taken)
                .into_iter()
                .max_by_key(|(a, b)| b - a);
            let Some((from, to)) = room.filter(|(a, b)| b - a >= SHORTEST_MS.min(s.to - s.from))
            else {
                continue;
            };
            let Some(shot) = self.shot(&s.on, from, to, CLOSEST) else {
                continue;
            };
            // In a short stay both ways are quicker, so that it still rests in between.
            let k = ((to - from) as f32 * 0.7 / (MOVE_MS.0 + MOVE_MS.1) as f32).min(1.0);
            let [x, y] = shot.at;
            out.push(Zoom {
                id: format!("z{}", out.len()),
                start_ms: from,
                end_ms: to,
                target: ZoomTarget::Fixed { x, y },
                scale: shot.scale,
                easing: CURVE.into(),
                zoom_in_ms: (MOVE_MS.0 as f32 * k) as u32,
                zoom_out_ms: (MOVE_MS.1 as f32 * k) as u32,
                layer: 0,
                cam_action: None,
                smart_typing: false,
                easing_out: None,
            });
        }
        Some(out)
    }
}

#[cfg(test)]
#[path = "quiet_tests.rs"]
mod tests;
