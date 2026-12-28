use crate::export::remap::TimeMap;

// A moment that was cut out by less than this still belongs to the picture beside the cut, in seconds.
const NEAR: f64 = 0.08;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Part {
    from: f64,
    to: f64,
    factor: f64,
    at: f64,
    secs: f64,
}

impl Part {
    fn of(&self, t: f64) -> f64 {
        self.at + ((t - self.from) / self.factor).clamp(0.0, self.secs)
    }
}

// Where a moment of the recording lies in the finished film, to the picture. All times are seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct FilmClock {
    parts: Vec<Part>,
}

impl FilmClock {
    // INVARIANT: counts the pictures that the export writes, as the recording's own sound does. Adding up
    // lengths instead runs away from the film by up to a picture with every cut.
    pub fn of(map: &TimeMap, fps: u64) -> Self {
        let per = 1.0 / fps as f64;
        let mut before = 0u64;
        let mut parts = Vec::new();
        for r in map.runs(fps) {
            let s = &map.segments()[r.seg];
            parts.push(Part {
                from: r.k_start as f64 * per,
                to: s.clip_end as f64 / 1000.0,
                factor: s.factor,
                at: before as f64 * per,
                secs: r.len as f64 * per,
            });
            before += r.len;
        }
        Self { parts }
    }

    pub fn secs(&self) -> f64 {
        self.parts.last().map_or(0.0, |p| p.at + p.secs)
    }

    // Every place where a moment is shown. A clip that was copied shows it twice.
    pub fn places(&self, ms: u32) -> Vec<f64> {
        let t = ms as f64 / 1000.0;
        let inside = self.parts.iter().filter(|p| p.from <= t && t < p.to);
        let all: Vec<f64> = inside.map(|p| p.of(t)).collect();
        if !all.is_empty() {
            return all;
        }
        let off = |p: &Part| (p.from - t).max(t - p.to);
        let near = self.parts.iter().filter(|p| off(p) <= NEAR);
        let nearest = near.min_by(|a, b| off(a).total_cmp(&off(b)));
        nearest.map(|p| p.of(t)).into_iter().collect()
    }

    // The stretches of film in which something from `start_ms` to `end_ms` is shown. What touches is one.
    pub fn spans(&self, start_ms: u32, end_ms: u32) -> Vec<(f64, f64)> {
        let (a, b) = (start_ms as f64 / 1000.0, end_ms as f64 / 1000.0);
        let mut out: Vec<(f64, f64)> = Vec::new();
        for p in &self.parts {
            let (from, to) = (a.max(p.from), b.min(p.to));
            if from >= to {
                continue;
            }
            let (from, to) = (p.of(from), p.of(to));
            match out.last_mut() {
                Some(last) if from - last.1 < 0.02 => last.1 = to,
                _ => out.push((from, to)),
            }
        }
        out
    }
}

#[cfg(test)]
#[path = "clock_tests.rs"]
mod tests;
