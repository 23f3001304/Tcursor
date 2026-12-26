pub mod cursorpreview;
pub mod draw;
pub mod pack;
pub mod path;

// SEAM: everything outside this folder names these modules at `export::cursor::<name>`.
pub use draw::{busy, captured, cursordraw, cursormorph, sprite, stamp};
pub use pack::{cursorset, pack_import, pack_template};

use crate::events::model::{EventKind, MouseEvent, ScreenInfo};
use crate::export::coordmap::to_frame;
use crate::export::cursor::draw::tilt;
use crate::export::types::FramePoint;

pub struct Cursor {
    events: Vec<MouseEvent>,
    downs: Vec<MouseEvent>,
    screen: ScreenInfo,
    idx: usize,
    path: path::PathModel,
    smooth: f32,
    ideal: f32,
    tilt: tilt::Tilt,
    tilt_max: f32,
}

fn without_pause_bursts(events: Vec<MouseEvent>) -> Vec<MouseEvent> {
    let mut out: Vec<MouseEvent> = Vec::with_capacity(events.len());
    for run in events.chunk_by(|a, b| a.t == b.t) {
        let clicks = run.iter().filter(|e| e.kind == EventKind::Down).count();
        if clicks < 2 {
            out.extend_from_slice(run);
        } else if let Some(last) = run.last() {
            out.push(MouseEvent {
                kind: EventKind::Move,
                button: None,
                ..*last
            });
        }
    }
    out
}

impl Cursor {
    pub fn new(events: Vec<MouseEvent>, screen: ScreenInfo, smoothness: f32) -> Self {
        let events = without_pause_bursts(events);
        let path = path::PathModel::new(&events, &screen);
        let down = |e: &&MouseEvent| e.kind == EventKind::Down;
        Self {
            downs: events.iter().filter(down).copied().collect(),
            events,
            screen,
            idx: 0,
            path,
            smooth: smoothness.clamp(0.0, 1.0),
            ideal: 0.0,
            tilt: tilt::Tilt::new(),
            tilt_max: 0.0,
        }
    }

    pub fn set_smoothness(&mut self, s: f32) {
        self.smooth = s.clamp(0.0, 1.0);
    }

    pub fn set_idealize(&mut self, s: f32) {
        self.ideal = s.clamp(0.0, 1.0);
    }

    pub fn set_tilt(&mut self, t: f32) {
        self.tilt_max = tilt::max_deg(t);
        if self.tilt_max <= 0.0 {
            self.tilt.reset();
        }
    }

    pub fn tilt_deg(&self) -> f32 {
        self.tilt.angle_deg()
    }

    pub fn downs(&self) -> &[MouseEvent] {
        &self.downs
    }

    pub fn screen(&self) -> ScreenInfo {
        self.screen
    }

    pub fn clicks(&self) -> Vec<(u32, f32, f32)> {
        let (w, h) = (self.screen.w.max(1) as f32, self.screen.h.max(1) as f32);
        self.downs
            .iter()
            .map(|e| {
                let p = to_frame(&self.screen, e.x, e.y);
                (e.t, (p.x / w).clamp(0.0, 1.0), (p.y / h).clamp(0.0, 1.0))
            })
            .collect()
    }

    pub fn reset(&mut self) {
        self.idx = 0;
        self.tilt.reset();
    }

    pub fn at(&mut self, t_ms: u32, dt_ms: f32) -> FramePoint {
        while self.idx + 1 < self.events.len() && self.events[self.idx + 1].t <= t_ms {
            self.idx += 1;
        }
        let raw = self.raw_at(t_ms);
        let before_first = self.events.first().map_or(true, |e| e.t > t_ms);
        let (fx, fy) = if before_first || (self.smooth <= 0.0 && self.ideal <= 0.0) {
            (raw.x, raw.y)
        } else {
            self.path
                .at(t_ms, self.smooth, self.ideal)
                .unwrap_or((raw.x, raw.y))
        };
        if self.tilt_max > 0.0 {
            let k = tilt::ref_scale(self.screen.w);
            self.tilt.step(fx * k, fy * k, dt_ms, self.tilt_max);
        }
        FramePoint { x: fx, y: fy }
    }

    fn raw_at(&self, t_ms: u32) -> FramePoint {
        let e0 = match self.events.get(self.idx) {
            Some(e) if e.t <= t_ms => e,
            _ => {
                return FramePoint {
                    x: self.screen.w as f32 / 2.0,
                    y: self.screen.h as f32 / 2.0,
                }
            }
        };
        if let Some(e1) = self.events.get(self.idx + 1) {
            let span = (e1.t - e0.t).max(1) as f32;
            let f = ((t_ms - e0.t) as f32 / span).clamp(0.0, 1.0);
            let at = to_frame(&self.screen, e0.x, e0.y);
            return FramePoint {
                x: at.x + (e1.x - e0.x) as f32 * f,
                y: at.y + (e1.y - e0.y) as f32 * f,
            };
        }
        to_frame(&self.screen, e0.x, e0.y)
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
