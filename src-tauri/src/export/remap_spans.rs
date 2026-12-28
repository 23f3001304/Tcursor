use super::{Segment, TimeMap};
use crate::edit::model::EditDoc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipSpan {
    pub clip: usize,
    pub plan_start: usize,
    pub plan_len: usize,
    pub first_k: u64,
    // Empty film, without a recording.
    pub scene: bool,
}

// The recorded pictures that one segment shows, and in how many pictures of the finished video.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub seg: usize,
    pub k_start: u64,
    pub k_end: u64,
    pub len: u64,
}

impl TimeMap {
    // The map of a whole project, with its scenes.
    pub fn of(doc: &EditDoc, recorded_ms: u32) -> TimeMap {
        let full = doc.with_scenes(recorded_ms);
        let map = TimeMap::build(&doc.trim, &doc.cuts, &doc.speed, &doc.clips, full);
        let scenes_from = match doc.clip_ms {
            0 => u32::MAX,
            end => end,
        };
        TimeMap { scenes_from, ..map }
    }

    pub fn is_scene(&self, s: &Segment) -> bool {
        s.clip_start >= self.scenes_from
    }

    // INVARIANT: a slow or fast segment ends on the picture where the output clock says it ends. Counting
    // each one by itself loses up to 1 / factor pictures, and everything after it runs early.
    pub fn runs(&self, fps: u64) -> Vec<Run> {
        let (mut out, mut at) = (Vec::new(), 0u64);
        for (seg, s) in self.segments().iter().enumerate() {
            let Some((k_start, k_end)) = self.frame_bounds(seg, fps) else {
                continue;
            };
            let len = if s.factor == 1.0 {
                k_end - k_start + 1
            } else {
                let end = s.out_start + (s.clip_end - s.clip_start) as f64 / s.factor;
                let until = (end * fps as f64 / 1000.0).round() as u64;
                until.saturating_sub(at).max(1)
            };
            at += len;
            out.push(Run {
                seg,
                k_start,
                k_end,
                len,
            });
        }
        out
    }

    pub fn out_spans(&self, start_ms: u32, end_ms: u32) -> Vec<(u32, u32)> {
        let mut pieces: Vec<(f64, f64)> = Vec::new();
        for s in self.segments() {
            let (a, b) = (start_ms.max(s.clip_start), end_ms.min(s.clip_end));
            if a >= b {
                continue;
            }
            let at = |t: u32| s.out_start + (t - s.clip_start) as f64 / s.factor;
            match pieces.last_mut() {
                Some(last) if last.1 == at(a) => last.1 = at(b),
                _ => pieces.push((at(a), at(b))),
            }
        }
        pieces
            .into_iter()
            .map(|(a, b)| (a.round() as u32, b.round() as u32))
            .filter(|(a, b)| a < b)
            .collect()
    }

    pub fn clip_spans(&self, fps: u64) -> Vec<ClipSpan> {
        let mut out: Vec<ClipSpan> = Vec::new();
        let mut at = 0usize;
        for r in self.runs(fps) {
            let (s, n) = (&self.segments()[r.seg], r.len as usize);
            match out.last_mut() {
                Some(last) if last.clip == s.clip => last.plan_len += n,
                _ => out.push(ClipSpan {
                    clip: s.clip,
                    plan_start: at,
                    plan_len: n,
                    first_k: r.k_start,
                    scene: self.is_scene(s),
                }),
            }
            at += n;
        }
        out
    }
}

#[cfg(test)]
#[path = "remap_spans_tests.rs"]
mod tests;
