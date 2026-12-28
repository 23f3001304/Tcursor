use crate::edit::clip::Clip;
use crate::edit::model::EditDoc;
use crate::export::remap::TimeMap;

// A scene is a stretch of film that has no recording: words and graphics on the background. Its time lies after the
// end of the recording, so everything that stands on it is placed the same way as on the recording.
impl EditDoc {
    pub fn is_scene(&self, c: &Clip) -> bool {
        self.clip_ms > 0 && c.src_in_ms >= self.clip_ms
    }

    // A film that shows nothing of a recording: everything in it is drawn.
    pub fn only_scenes(&self) -> bool {
        !self.clips.is_empty() && self.clips.iter().all(|c| self.is_scene(c))
    }

    // How long the recording and its scenes are together, when the recording is that long.
    pub fn with_scenes(&self, recorded_ms: u32) -> u32 {
        let scenes = self.clips.iter().filter(|c| self.is_scene(c));
        scenes.map(|c| c.src_out_ms).fold(recorded_ms, u32::max)
    }

    // Moves everything on the clock of the recording. INVARIANT: what has no length afterwards is gone.
    pub fn moved(&mut self, to: impl Fn(u32) -> u32) {
        let span = |a: &mut u32, b: &mut u32| {
            let empty = a == b;
            (*a, *b) = (to(*a), to(*b));
            *a < *b || empty
        };
        self.clips
            .retain_mut(|c| span(&mut c.src_in_ms, &mut c.src_out_ms));
        self.zooms
            .retain_mut(|z| span(&mut z.start_ms, &mut z.end_ms));
        self.cuts
            .retain_mut(|c| span(&mut c.start_ms, &mut c.end_ms));
        self.speed
            .retain_mut(|s| span(&mut s.start_ms, &mut s.end_ms));
        self.layout
            .retain_mut(|l| span(&mut l.start_ms, &mut l.end_ms));
        self.effects
            .retain_mut(|e| span(&mut e.start_ms, &mut e.end_ms));
        self.texts
            .retain_mut(|t| span(&mut t.start_ms, &mut t.end_ms));
        self.looks
            .retain_mut(|k| k.whole || span(&mut k.start_ms, &mut k.end_ms));
        self.sounds.retain_mut(|s| s.moved(&to));
        for c in &mut self.captions {
            for w in &mut c.words {
                span(&mut w.start_ms, &mut w.end_ms);
            }
        }
        self.captions
            .retain_mut(|c| span(&mut c.start_ms, &mut c.end_ms));
        for m in &mut self.camera_moves {
            m.t_ms = to(m.t_ms);
        }
    }
}

// A place in the finished video where a scene begins or ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    pub at_ms: u32,
    pub from: bool,
    pub to: bool,
    // How long the window takes to come out of a scene, or to leave into one.
    pub melt_ms: u32,
}

pub fn edges(doc: &EditDoc, map: &TimeMap) -> Vec<Edge> {
    let joins = map.segments().windows(2);
    let joins = joins.filter(|w| w[0].clip != w[1].clip);
    let all = joins.map(|w| {
        let want = doc.clips.get(w[1].clip).map_or(0, |c| c.transition_in_ms);
        Edge {
            at_ms: w[1].out_start.round() as u32,
            from: map.is_scene(&w[0]),
            to: map.is_scene(&w[1]),
            melt_ms: want.min(map.clip_out_ms(w[1].clip)),
        }
    });
    all.filter(|e| e.from || e.to).collect()
}

// A block that ends this near to an edge was meant to end on it.
const NEAR_MS: u32 = 60;

impl Edge {
    // Something that stands on a scene is there until the last picture of it when a hard cut follows, and melts
    // away together with the window that comes. Its place in the video, and which of its ends are such cuts.
    pub fn fit(edges: &[Edge], (start, end): (u32, u32)) -> ((u32, u32), (bool, bool)) {
        let near = |t: u32| move |e: &&Edge| e.at_ms.abs_diff(t) <= NEAR_MS;
        let hard = |e: &Edge| e.melt_ms == 0 || (e.from && e.to);
        let into = edges.iter().filter(|e| e.to).find(near(start));
        let out = edges.iter().filter(|e| e.from).find(near(end));
        let first = into.map_or(start, |e| e.at_ms);
        let last = out.map_or(end, |e| e.at_ms + if hard(e) { 0 } else { e.melt_ms });
        (
            (first, last),
            (into.is_some_and(hard), out.is_some_and(hard)),
        )
    }
}

#[cfg(test)]
#[path = "scene_tests.rs"]
mod tests;
