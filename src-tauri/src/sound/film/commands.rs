use super::keep::{film_sound, wav, FilmSound};
use super::time::place::placed;
use super::FilmClock;
use crate::edit::model::EditDoc;
use crate::edit::seed::{load_or_seed, true_duration_ms};
use crate::export::preview::thumbs::preview_audio_shifts;
use crate::export::remap::TimeMap;
use crate::session::paths::ProjectPaths;
use crate::sound::dsp::stereo::Stereo;
use crate::sound::effects::{self, kit::Make};
use crate::sound::music::{self, Ask};
use crate::sound::{catalog, RATE};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

const FPS: u64 = 60;
// How many points a wave on the timeline has for each second, and the most it has.
const WAVE_A_SECOND: f32 = 50.0;
const WAVE_MOST: usize = 6_000;
// A style is tried with a piece that has a beginning, a middle and an end.
const TRIED_SECS: f32 = 15.0;

// The loudest point of each small stretch, from 0 to 255, evenly over the length of a sound.
fn wave(x: &Stereo) -> Vec<u8> {
    let secs = x.len() as f32 / RATE as f32;
    let n = ((secs * WAVE_A_SECOND) as usize).clamp(8, WAVE_MOST);
    let top = x.peak().max(1e-6);
    (0..n)
        .map(|k| {
            let part = x.len() * k / n..x.len() * (k + 1) / n;
            let both = x.l[part.clone()].iter().chain(&x.r[part]);
            let high = both.fold(0.0f32, |a, v| a.max(v.abs())) / top;
            (high.powf(0.7) * 255.0).round() as u8
        })
        .collect()
}

#[derive(Serialize, Default, Debug)]
pub struct Heard {
    // The file with all added sounds on the clock of the finished film. Empty when there are none.
    pub path: String,
    pub waves: BTreeMap<String, Vec<u8>>,
}

fn map_of(doc: &EditDoc, paths: &ProjectPaths) -> TimeMap {
    let long = true_duration_ms(paths);
    let long = if long == 0 { doc.clip_ms } else { long };
    TimeMap::build(&doc.trim, &doc.cuts, &doc.speed, &doc.clips, long)
}

pub(crate) fn heard(paths: &ProjectPaths) -> Result<Heard, String> {
    let doc = load_or_seed(paths);
    if doc.sounds.is_empty() {
        return Ok(Heard::default());
    }
    let clock = FilmClock::of(&map_of(&doc, paths), FPS);
    let of = FilmSound {
        sounds: &doc.sounds,
        clock: &clock,
        mic_shift_ms: preview_audio_shifts(paths).0,
        mic_volume: doc.settings.audio_mic_volume,
    };
    let path = film_sound(paths, &of)?;
    let mut waves = BTreeMap::new();
    // INVARIANT: a muted sound has a wave too, or its block would look empty.
    let mut all = doc.sounds.clone();
    all.iter_mut()
        .for_each(|s| (s.muted, s.gain) = (false, 1.0));
    for p in placed(&all, &clock) {
        if !waves.contains_key(&p.item.id) {
            let x = of.one(&paths.folder, &p, &mut Vec::new())?;
            waves.insert(p.item.id.clone(), wave(&x));
        }
    }
    Ok(Heard {
        path: path.map_or_else(String::new, |p| p.to_string_lossy().into_owned()),
        waves,
    })
}

#[tauri::command]
pub async fn film_sounds(folder: String) -> Result<Heard, String> {
    let paths = ProjectPaths {
        folder: PathBuf::from(folder),
    };
    tauri::async_runtime::spawn_blocking(move || heard(&paths))
        .await
        .map_err(|e| e.to_string())?
}

// Something to listen to before it is added: an effect as it would be, or a short piece in a style.
#[derive(Deserialize, Debug)]
pub struct Trial {
    kind: String,
    #[serde(default)]
    style: String,
    secs: Option<f32>,
    #[serde(default)]
    pitch: f32,
    strength: Option<f32>,
    #[serde(default)]
    take: u32,
}

pub(crate) fn tried(t: &Trial) -> Option<Stereo> {
    if t.kind == crate::edit::sound::MUSIC {
        return music::make(&Ask {
            style: t.style.clone(),
            secs: TRIED_SECS,
            take: t.take,
            ..Ask::default()
        });
    }
    let e = catalog::effect(&t.kind)?;
    let secs = t.secs.unwrap_or(e.secs).clamp(e.least, e.most);
    let make = Make {
        secs,
        pitch: t.pitch,
        strength: t.strength.unwrap_or(crate::edit::sound::DEFAULT_STRENGTH),
        take: t.take,
    };
    effects::make(&t.kind, &make)
}

// A whole WAV file as bytes, so that nothing is written for a sound that is only tried.
#[tauri::command]
pub async fn try_sound(trial: Trial) -> Result<tauri::ipc::Response, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let x = tried(&trial).ok_or("This sound is not known.")?;
        let mut out = std::io::Cursor::new(Vec::new());
        wav(&x, &mut out).map_err(|e| e.to_string())?;
        Ok(tauri::ipc::Response::new(out.into_inner()))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
#[path = "commands_tests.rs"]
mod tests;
