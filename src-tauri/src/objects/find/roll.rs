use crate::edit::object::{Object, Of};
use crate::events::model::EventLog;
use crate::export::pipeline::ffio::RawDecoder;
use crate::export::pipeline::probe::probe_video;
use crate::export::pipeline::timeline::build_timeline;
use crate::export::render::OUT_FPS;
use crate::export::render::{even_screen, webcam_size};
use crate::session::paths::ProjectPaths;
use anyhow::{Context, Result};
use std::path::PathBuf;

// The longest side of a picture that a model looks at and that a shape is kept in.
const LONG: u32 = 1280;
// Fine enough to see where a button ends.
const SHARP: u32 = 1920;
// Decoding starts this many pictures early: the one on show at a moment may be older than it.
const RUN_UP: u64 = 30;

#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    // One byte for each point, at the full size of the recording.
    Grey,
    // Three bytes for each point, no larger than a model needs it.
    Colour,
    // The same, for finding the sides of a card.
    Sharp,
}

// The pictures of a recording in the order they are shown, on the same grid as the export.
pub struct Roll {
    film: PathBuf,
    begins_ms: u64,
    crop: Option<(u32, u32)>,
    pub size: (u32, u32),
    look: Look,
    // How long the recording is.
    pub all_ms: u32,
}

// The picture that is on show at a moment, and the first moment it is on show at.
pub fn nth_at(ms: u32) -> u64 {
    (ms as u64 * OUT_FPS).div_ceil(1000)
}

pub fn first_ms(nth: u64) -> u32 {
    match nth {
        0 => 0,
        n => ((n - 1) * 1000 / OUT_FPS + 1) as u32,
    }
}

fn at_most((w, h): (u32, u32), long: u32) -> (u32, u32) {
    let k = (long as f32 / w.max(h) as f32).min(1.0);
    let of = |v: u32| (((v as f32 * k).round() as u32) & !1).max(2);
    (of(w), of(h))
}

impl Roll {
    pub fn open(paths: &ProjectPaths, o: &Object, look: Look) -> Result<Roll> {
        let log = EventLog::load(&paths.events()).context("load events.json")?;
        let tl = build_timeline(paths, &log, OUT_FPS as u32);
        let begin = tl.frames[0];
        let end = (*tl.frames.last().unwrap_or(&begin)).max(begin + 1);
        let (film, begins_ms, crop, full) = match o.of {
            Of::Screen => {
                let v = probe_video(&paths.video())?;
                let (w, h, crop) = even_screen(v.w, v.h);
                (paths.video(), 0, crop, (w, h))
            }
            Of::Cam => {
                let v = probe_video(&paths.webcam())?;
                let (w, h, _) = webcam_size(&v);
                (paths.webcam(), begin, None, (w, h))
            }
        };
        Ok(Roll {
            film,
            begins_ms,
            crop,
            size: match look {
                Look::Grey => full,
                Look::Colour => at_most(full, LONG),
                Look::Sharp => at_most(full, SHARP),
            },
            look,
            all_ms: (end - begin) as u32,
        })
    }

    pub fn bytes(&self) -> usize {
        let points = self.size.0 as usize * self.size.1 as usize;
        match self.look {
            Look::Grey => points,
            _ => points * 3,
        }
    }

    // Shows pictures `from` to `to`, the last one included, for as long as `see` wants more. A film that ends
    // earlier just ends.
    pub fn run(
        &self,
        from: u64,
        to: u64,
        see: &mut dyn FnMut(u64, &[u8]) -> Result<bool>,
    ) -> Result<()> {
        let begin = from.saturating_sub(RUN_UP);
        let seek = self.begins_ms + begin * 1000 / OUT_FPS;
        let format = match self.look {
            Look::Grey => "gray",
            _ => "rgb24",
        };
        let bytes = self.bytes();
        let mut dec = RawDecoder::spawn(
            &self.film,
            OUT_FPS as f64,
            false,
            (seek > 0).then_some(seek),
            self.crop,
            None,
            Some(self.size),
            format,
            bytes,
        )?;
        let mut buf = vec![0; bytes];
        for nth in begin..=to {
            if !dec.read_frame(&mut buf)? || (nth >= from && !see(nth, &buf)?) {
                break;
            }
        }
        Ok(())
    }

    // The same from the last to the first. A film can only be read forwards, so it goes back in short pieces that
    // are kept while they are shown.
    pub fn back(
        &self,
        from: u64,
        to: u64,
        see: &mut dyn FnMut(u64, &[u8]) -> Result<bool>,
    ) -> Result<()> {
        const ROOM: usize = 160 << 20;
        let piece = (ROOM / self.bytes()).clamp(4, 120) as u64;
        let mut end = from + 1;
        while end > to {
            let begin = end.saturating_sub(piece).max(to);
            let mut kept: Vec<(u64, Vec<u8>)> = Vec::new();
            self.run(begin, end - 1, &mut |nth, px| {
                // Most pictures of a recorded screen are the same as the one before.
                if kept.last().is_none_or(|(_, was)| was != px) {
                    kept.push((nth, px.to_vec()));
                }
                Ok(true)
            })?;
            for (nth, px) in kept.iter().rev() {
                if !see(*nth, px)? {
                    return Ok(());
                }
            }
            end = begin;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "roll_tests.rs"]
mod tests;
