mod quiet;
mod stirs;

use super::workspace::Workspace;
use crate::ai::context::take::sh;
use crate::ai::director::eyes::Frame;
use crate::ai::screen::change::{change, named};
use crate::ai::screen::shots::advice::Happening;
use crate::ai::screen::shots::framing::{frame, shown, Shot};
use crate::ai::screen::{Area, Screen, Sort, Thing, ALL};
use crate::edit::model::{Zoom, ZoomTarget};
use std::collections::BTreeMap;
use std::sync::Arc;
use stirs::Stir;

// Moments closer together than this are one and the same screen.
const SAME_MS: u32 = 100;
// When a click is looked at again to see what came of it.
const AFTER_MS: [u32; 3] = [250, 600, 1_200];
const BEFORE_MS: u32 = 120;
// A change smaller than this part of the screen is a blinking line or a hover.
const LEAST: f32 = 0.0012;
const MOST_CHANGES: usize = 6;
const PAUSE_MS: u32 = 2_500;
// A page that differs by more than this from what it was and from what it becomes is on its way.
const HALFWAY: f32 = 0.03;
// A thing that a click can be meant for is smaller than this. Anything larger is the ground it lies on.
const TARGET: f32 = 0.12;

// What was found on the recorded screen so far, by moment.
#[derive(Default)]
pub struct Sight {
    pub(super) stirs: Option<Vec<Stir>>,
    screens: BTreeMap<u32, Arc<Screen>>,
    clicks: BTreeMap<u32, Happening>,
    // Where and how close the zooms are that were worked out from a box.
    framed: Vec<([f32; 2], f32)>,
}

// The thing a click was meant for: a surface before the click, or the one it turned into.
fn target(before: &Screen, after: &Screen, x: f32, y: f32) -> Option<Thing> {
    let small = |t: &&Thing| t.at.size() < TARGET && t.sort != Sort::Picture;
    let was = before.at(x, y).filter(small);
    let now = after.at(x, y).filter(small);
    let panel = |t: &&Thing| t.sort == Sort::Panel;
    let same = |t: &&Thing| was.is_none_or(|w| t.name.contains(&w.name));
    let found = was.filter(panel).or(now.filter(panel).filter(same));
    found.or(was).or(now).cloned()
}

impl Workspace {
    pub fn screen(&mut self, ms: u32) -> Arc<Screen> {
        let key = ms / SAME_MS;
        if let Some(s) = self.sight.screens.get(&key) {
            return s.clone();
        }
        let seen = self.eyes.recording(ms).ok();
        let found = seen.map_or_else(Screen::default, |f| self.read(&f));
        self.keep(key, found)
    }

    fn read(&mut self, f: &Frame) -> Screen {
        let words = self.eyes.read(f);
        Screen::of(f, &words)
    }

    fn keep(&mut self, key: u32, s: Screen) -> Arc<Screen> {
        let s = Arc::new(s);
        self.sight.screens.insert(key, s.clone());
        s
    }

    // What a click hit and what it changed. The next click ends the time in which it can do so.
    pub fn happening(&mut self, i: usize) -> Option<Happening> {
        let clicks = self.take.clicks();
        let c = clicks.get(i)?;
        if let Some(h) = self.sight.clicks.get(&c.t_ms) {
            return Some(h.clone());
        }
        let end = clicks.get(i + 1).map_or(self.take.dur_ms, |n| n.t_ms);
        let last = end.saturating_sub(BEFORE_MS).max(c.t_ms);
        let mut at = vec![c.t_ms.saturating_sub(BEFORE_MS)];
        at.extend(AFTER_MS.map(|a| (c.t_ms + a).min(last)));
        at.dedup();
        let seen: Vec<Frame> = self.eyes.recordings(&at).into_iter().flatten().collect();
        let (first, rest) = seen.split_first().filter(|s| !s.1.is_empty())?;
        let settled = rest.last()?;
        let done = rest
            .iter()
            .position(|f| change(f, settled).iter().all(|a| a.size() < LEAST))
            .unwrap_or(rest.len() - 1);
        let before = self.read(first);
        let after = self.read(settled);
        let on = target(&before, &after, c.x, c.y);
        let mut changed: Vec<Thing> = Vec::new();
        for part in change(first, settled) {
            let t = named(&part, &after);
            let clicked = on.as_ref().is_some_and(|o| t.at.inside(&o.at) > 0.6);
            let told = changed.iter().any(|k| t.at.inside(&k.at) > 0.8);
            if part.size() >= LEAST && !clicked && !told && changed.len() < MOST_CHANGES {
                changed.push(t);
            }
        }
        let settled = at.get(done + 1).copied().unwrap_or(last);
        let h = Happening {
            at: c.t_ms,
            on,
            changed,
            done: settled.max(self.typed(c.t_ms, end)),
        };
        self.keep(at[0] / SAME_MS, before);
        self.keep(at[at.len() - 1] / SAME_MS, after);
        self.sight.clicks.insert(c.t_ms, h.clone());
        Some(h)
    }

    // The click that is changing the page at this moment, with when it began and when it is over.
    pub fn changing(&mut self, ms: u32) -> Option<(u32, u32)> {
        let clicks = self.take.clicks();
        let i = clicks.iter().rposition(|c| c.t_ms <= ms)?;
        let from = clicks[i].t_ms;
        let next = clicks.get(i + 1).map_or(self.take.dur_ms, |n| n.t_ms);
        let last = (from + AFTER_MS[2]).min(next.saturating_sub(BEFORE_MS));
        if ms <= from || ms >= last {
            return None;
        }
        let at = [from.saturating_sub(BEFORE_MS), ms, last];
        let seen: Vec<Frame> = self.eyes.recordings(&at).into_iter().flatten().collect();
        let [before, now, after] = seen.as_slice() else {
            return None;
        };
        let much = |a, b| change(a, b).iter().map(Area::size).sum::<f32>() > HALFWAY;
        let halfway = much(before, now) && much(now, after);
        let done = self.happening(i).filter(|_| halfway)?.done;
        Some((from, if done > ms { done } else { last }))
    }

    // When the typing that began soon after a click is over. The start when there was none.
    fn typed(&self, from: u32, to: u32) -> u32 {
        let keys = self.take.typing.iter().map(|&t| sh(t, self.take.shift));
        let mut keys: Vec<u32> = keys.filter(|t| (from..to).contains(t)).collect();
        keys.sort_unstable();
        let goes_on = |last: u32, t: u32| if t <= last + PAUSE_MS { t } else { last };
        keys.into_iter().fold(from, goes_on)
    }

    // Where the recorded picture lies in the finished one, before any zoom.
    pub fn window(&mut self, ms: u32) -> Area {
        let Some(out) = self.clock().nearest(ms) else {
            return ALL;
        };
        self.eyes.window(&self.draft, out).unwrap_or(ALL)
    }

    // The things on the screen while a zoom rests: a click may have changed them on the way.
    fn during(&mut self, from: u32, to: u32) -> Vec<Thing> {
        let (a, b) = (from + (to - from) / 3, to - (to - from) / 6);
        let mut all = self.screen(a).things.clone();
        let later = self.screen(b);
        let new = |t: &&Thing| !all.iter().any(|o| o.at.same(&t.at) > 0.9);
        let new: Vec<Thing> = later.things.iter().filter(new).cloned().collect();
        all.extend(new);
        all
    }

    pub fn shot(&mut self, on: &Area, from: u32, to: u32, closest: f32) -> Option<Shot> {
        let things = self.during(from, to);
        let shot = frame(on, &self.window(from), &things, closest)?;
        self.sight.framed.push((shot.at, shot.scale));
        Some(shot)
    }

    // What a zoom of the draft shows while it rests. One that follows the pointer shows no fixed part.
    pub fn shown(&mut self, z: &Zoom) -> Option<Shot> {
        let ZoomTarget::Fixed { x, y } = z.target else {
            return None;
        };
        let things = self.during(z.start_ms, z.end_ms);
        let mut s = shown([x, y], z.scale, &self.window(z.start_ms), &things);
        let same = |f: &([f32; 2], f32)| *f == ([x, y], z.scale);
        // Nothing better was found for this one, so there is nothing to say about it.
        if self.sight.framed.iter().any(same) {
            s.cuts.clear();
        }
        Some(s)
    }

    pub fn shots(&mut self) -> Vec<(Zoom, Shot)> {
        let zooms = self.draft.zooms.clone();
        let one = |z: Zoom| self.shown(&z).map(|s| (z, s));
        zooms.into_iter().filter_map(one).collect()
    }
}

#[cfg(test)]
#[path = "sight_tests.rs"]
pub(super) mod tests;
