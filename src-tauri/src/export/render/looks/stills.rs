use crate::edit::model::EffectRegion;
use crate::export::fx::mask::privacy::privacy_at;
use crate::export::fx::mask::veil::apply_nv12;
use crate::export::gpu::frame::Still;
use crate::export::pipeline::one_frame::screen_at;
use crate::export::render::FrameRenderer;
use std::path::PathBuf;
use std::sync::Arc;

const KEPT: usize = 16;

// Where the recording is, for looks that show other moments of it.
#[derive(Clone, Default)]
pub struct Film {
    pub path: PathBuf,
    pub crop: Option<(u32, u32)>,
    pub dims: (u32, u32),
}

type Kept = Vec<(u32, Arc<Vec<u8>>)>;

#[derive(Default)]
pub struct Stills {
    pub film: Film,
    // Hidden parts of the recording, on the recording's own clock.
    pub masks: Vec<EffectRegion>,
    raw: Kept,
    shown: Kept,
    rev: u64,
}

fn found(kept: &Kept, ms: u32) -> Option<Arc<Vec<u8>>> {
    kept.iter().find(|k| k.0 == ms).map(|k| k.1.clone())
}

fn keep(kept: &mut Kept, ms: u32, px: Arc<Vec<u8>>) {
    if kept.len() >= KEPT {
        kept.remove(0);
    }
    kept.push((ms, px));
}

impl Stills {
    pub fn changed(&mut self, rev: u64) {
        self.shown.clear();
        self.rev = rev;
    }

    fn raw(&mut self, ms: u32) -> Option<Arc<Vec<u8>>> {
        if let Some(px) = found(&self.raw, ms) {
            return Some(px);
        }
        let (w, h) = self.film.dims;
        let mut px = vec![0; w as usize * h as usize * 3 / 2];
        if let Err(e) = screen_at(&self.film.path, self.film.crop, ms, &mut px) {
            eprintln!("[LOOKS] still at {ms}ms: {e}");
            return None;
        }
        let px = Arc::new(px);
        keep(&mut self.raw, ms, px.clone());
        Some(px)
    }

    // INVARIANT: what is blurred or pixelated in the video is hidden in its stills too.
    pub fn at(&mut self, ms: u32) -> Option<Still> {
        let key = (ms, self.rev);
        if let Some(px) = found(&self.shown, ms) {
            return Some(Still { key, px });
        }
        let mut px = self.raw(ms)?;
        let (w, h) = self.film.dims;
        let masks = privacy_at(&self.masks, w, h, ms);
        if !masks.is_empty() {
            let own: &mut Vec<u8> = Arc::make_mut(&mut px);
            apply_nv12(own, w, h, &masks);
        }
        keep(&mut self.shown, ms, px.clone());
        Some(Still { key, px })
    }
}

impl FrameRenderer {
    pub(super) fn stills_of(&mut self, wanted: &[u32]) -> Vec<Still> {
        let stills = &mut self.looks.stills;
        let all: Vec<Option<Still>> = wanted.iter().map(|&ms| stills.at(ms)).collect();
        // INVARIANT: every look finds its own by their place in the list, so one that cannot be read
        // is not left out: another one stands in for it.
        let Some(spare) = all.iter().flatten().next().cloned() else {
            return Vec::new();
        };
        let all = all.into_iter();
        all.map(|s| s.unwrap_or_else(|| spare.clone())).collect()
    }
}

#[cfg(test)]
#[path = "stills_tests.rs"]
mod tests;
