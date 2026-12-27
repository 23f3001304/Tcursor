use crate::ai::context::moments::{collect, Moment, What};
use crate::ai::director::draft::workspace::Workspace;
use crate::ai::director::eyes::Frame;
use crate::ai::director::tools::screen::say_thing;
use crate::ai::plan::ops::space::free;
use crate::ai::screen::change::{change, named};
use crate::ai::screen::Area;

const STEP_MS: u32 = 500;
// Going once through a film takes about a fiftieth of its length. A long one is left alone.
const LONGEST_MS: u32 = 600_000;
// A smaller change is a blinking line or a clock.
const LEAST: f32 = 0.003;
// What a click sets going is told with the click.
const CLICK_MS: u32 = 1_500;
const MOST: usize = 16;
const SHORTEST_REST_MS: u32 = 1_500;

// A stretch in which the screen changes by itself, and where.
#[derive(Clone, Debug, PartialEq)]
pub struct Stir {
    pub from: u32,
    pub to: u32,
    pub on: Area,
}

// Neighbours that differ, put together to stretches. `clicked` says which moments belong to a click.
fn found(steps: &[(u32, Vec<Area>)], clicked: impl Fn(u32) -> bool) -> Vec<Stir> {
    let mut out: Vec<Stir> = Vec::new();
    for (at, parts) in steps.iter().filter(|s| !clicked(s.0)) {
        let Some(on) = parts.iter().copied().reduce(|a, b| a.with(&b)) else {
            continue;
        };
        let from = at.saturating_sub(STEP_MS);
        match out.last_mut().filter(|s| s.to >= from) {
            Some(s) => (s.to, s.on) = (*at, s.on.with(&on)),
            None => out.push(Stir { from, to: *at, on }),
        }
    }
    out
}

impl Workspace {
    pub fn stirs(&mut self) -> Vec<Stir> {
        if let Some(all) = &self.sight.stirs {
            return all.clone();
        }
        let mut steps: Vec<(u32, Vec<Area>)> = Vec::new();
        if self.take.dur_ms <= LONGEST_MS {
            let mut last: Option<Frame> = None;
            self.eyes.film(STEP_MS, &mut |at, f| {
                if let Some(l) = &last {
                    let mut parts = change(l, &f);
                    parts.retain(|a| a.size() >= LEAST);
                    steps.push((at, parts));
                }
                last = Some(f);
            });
        }
        let clicks: Vec<u32> = self.take.clicks().iter().map(|c| c.t_ms).collect();
        let of_click = |at: u32| {
            clicks
                .iter()
                .any(|&c| (c..c + CLICK_MS + STEP_MS).contains(&at))
        };
        let mut all = found(&steps, of_click);
        if all.len() > MOST {
            all.sort_by(|a, b| b.on.size().total_cmp(&a.on.size()));
            all.truncate(MOST);
            all.sort_by_key(|s| s.from);
        }
        self.sight.stirs = Some(all.clone());
        all
    }

    // Everything that happens in the recording, with what the screen does by itself. A stretch in which it
    // does something is not dead.
    pub fn moments(&mut self) -> Vec<Moment> {
        let stirs = self.stirs();
        let taken: Vec<(u32, u32)> = stirs.iter().map(|s| (s.from, s.to)).collect();
        let mut out = Vec::new();
        for m in collect(&self.take) {
            if !matches!(m.what, What::Quiet(_) | What::Idle(_)) {
                out.push(m);
                continue;
            }
            let rest = free(m.from, m.to, &taken).into_iter();
            let rest = rest.filter(|(s, e)| e - s >= SHORTEST_REST_MS);
            out.extend(rest.map(|(s, e)| Moment::new(s, e, m.what.clone())));
        }
        for s in &stirs {
            let thing = named(&s.on, &self.screen(s.to));
            out.push(Moment::new(s.from, s.to, What::Stir(say_thing(&thing))));
        }
        out.sort_by_key(|m| m.from);
        out
    }
}

#[cfg(test)]
#[path = "stirs_tests.rs"]
mod tests;
