use crate::edit::model::EditDoc;
use crate::export::remap::TimeMap;

// The one sentence about times, in every tool that takes or gives one.
pub const CLOCK: &str = "All times are seconds of the recording, not of the finished video: they stay the same when parts are cut, sped up or moved. A scene has a time of its own after the end of the recording.";

pub fn to_ms(secs: f64) -> Option<u32> {
    (secs.is_finite() && secs >= 0.0 && secs <= 1e6).then(|| (secs * 1000.0).round() as u32)
}

pub fn say(ms: u32) -> String {
    let s = format!("{:.2}", ms as f64 / 1000.0);
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub fn say_span(from: u32, to: u32) -> String {
    format!("{} to {}", say(from), say(to))
}

pub struct Clock {
    map: TimeMap,
}

impl Clock {
    pub fn of(doc: &EditDoc, dur_ms: u32) -> Self {
        Self {
            map: TimeMap::of(doc, dur_ms),
        }
    }

    pub fn finished_ms(&self) -> u32 {
        self.map.out_dur_ms()
    }

    // Where a moment of the recording lies in the finished video; `None` when it is not in it.
    pub fn finished_at(&self, ms: u32) -> Option<u32> {
        let inside = |s: &&crate::export::remap::Segment| s.clip_start <= ms && ms < s.clip_end;
        self.map.segments().iter().find(inside)?;
        Some(self.map.out_of(ms))
    }

    // The same, for a moment that may be the very end of a part that is kept.
    pub fn nearest(&self, ms: u32) -> Option<u32> {
        self.finished_at(ms)
            .or_else(|| self.finished_at(ms.checked_sub(1)?))
    }

    pub fn recorded_at(&self, out_ms: u32) -> u32 {
        self.map.clip_of(out_ms)
    }

    // How long a stretch of the recording lasts in the finished video.
    pub fn shown_ms(&self, from: u32, to: u32) -> u32 {
        let pieces = self.map.out_spans(from, to);
        pieces.iter().map(|(a, b)| b - a).sum()
    }

    // The stretches that are kept, in the order in which the finished video shows them.
    pub fn kept(&self) -> Vec<(u32, u32)> {
        let mut out: Vec<(u32, u32)> = Vec::new();
        for s in self.map.segments() {
            match out.last_mut() {
                Some(last) if last.1 == s.clip_start && !self.map.is_scene(s) => {
                    last.1 = s.clip_end
                }
                _ => out.push((s.clip_start, s.clip_end)),
            }
        }
        out
    }
}

#[cfg(test)]
#[path = "time_tests.rs"]
mod tests;
