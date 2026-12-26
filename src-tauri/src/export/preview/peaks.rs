use std::path::{Path, PathBuf};

use crate::export::preview::thumbs::{preview_audio_shifts, track_wav, wav_is_empty};
use crate::process::proc::{generate_once, tmp_sibling};
use crate::session::paths::ProjectPaths;

pub const PER_SEC: u32 = 50;
const SLICE_MS: f64 = 1000.0 / PER_SEC as f64;
const FORMAT: &str = "peaks1";

const SILENCE: f32 = 0.002;
const LOUDEST_NOISE: f32 = 0.03;
const QUIETEST_TOP: f32 = 0.02;
const CURVE: f32 = 0.6;

#[derive(serde::Serialize, Clone, Debug, PartialEq)]
pub struct AudioPeaks {
    pub per_sec: u32,
    pub peaks: Vec<u8>,
}

#[tauri::command]
pub async fn audio_peaks(folder: String, which: String) -> Result<AudioPeaks, String> {
    tauri::async_runtime::spawn_blocking(move || audio_peaks_blocking(folder, which))
        .await
        .map_err(|e| e.to_string())?
}

pub(crate) fn audio_peaks_blocking(folder: String, which: String) -> Result<AudioPeaks, String> {
    let paths = ProjectPaths {
        folder: PathBuf::from(&folder),
    };
    let wav = track_wav(&paths, &which)?;
    let mut peaks = Vec::new();
    if wav.exists() && !wav_is_empty(&wav) {
        let (mic, system) = preview_audio_shifts(&paths);
        let shift = if which == "mic" { mic } else { system };
        peaks = on_clip_clock(
            track_peaks(&paths, &wav, &which)?,
            shift,
            crate::edit::seed::true_duration_ms(&paths),
        );
    }
    Ok(AudioPeaks {
        per_sec: PER_SEC,
        peaks,
    })
}

fn track_peaks(paths: &ProjectPaths, wav: &Path, which: &str) -> Result<Vec<u8>, String> {
    let out = paths.folder.join(format!("{FORMAT}_{which}.bin"));
    generate_once(&out, || {
        let bytes = levels(&slice_peaks(wav)?);
        let tmp = tmp_sibling(&out);
        std::fs::write(&tmp, bytes)
            .and_then(|()| std::fs::rename(&tmp, &out))
            .map_err(|e| {
                let _ = std::fs::remove_file(&tmp);
                format!("write {out:?}: {e}")
            })
    })?;
    std::fs::read(&out).map_err(|e| format!("read {out:?}: {e}"))
}

fn slice_peaks(wav: &Path) -> Result<Vec<f32>, String> {
    let reader = hound::WavReader::open(wav).map_err(|e| format!("read {wav:?}: {e}"))?;
    let spec = reader.spec();
    let slicer = Slicer::new(spec.sample_rate, spec.channels);
    Ok(match spec.sample_format {
        hound::SampleFormat::Float => slicer.run(
            reader
                .into_samples::<f32>()
                .map_while(Result::ok)
                .map(f32::abs),
        ),
        hound::SampleFormat::Int => {
            let full = (1u64 << (spec.bits_per_sample.max(1) - 1)) as f32;
            slicer.run(
                reader
                    .into_samples::<i32>()
                    .map_while(Result::ok)
                    .map(|v| v.unsigned_abs() as f32 / full),
            )
        }
    })
}

struct Slicer {
    rate: u64,
    channels: u64,
}

impl Slicer {
    fn new(rate: u32, channels: u16) -> Self {
        Self {
            rate: rate.max(PER_SEC) as u64,
            channels: channels.max(1) as u64,
        }
    }

    fn end_of(&self, slice: u64) -> u64 {
        (slice + 1) * self.rate / PER_SEC as u64 * self.channels
    }

    fn run(&self, samples: impl Iterator<Item = f32>) -> Vec<f32> {
        let mut out = Vec::new();
        let (mut top, mut n, mut done, mut end) = (0.0f32, 0u64, 0u64, self.end_of(0));
        for v in samples {
            top = top.max(v);
            n += 1;
            if n == end {
                out.push(top.min(1.0));
                (top, done) = (0.0, n);
                end = self.end_of(out.len() as u64);
            }
        }
        if n > done {
            out.push(top.min(1.0));
        }
        out
    }
}

fn percentile(values: &mut [f32], p: f32) -> Option<f32> {
    let last = values.len().checked_sub(1)?;
    let at = (last as f32 * p).round() as usize;
    Some(*values.select_nth_unstable_by(at, f32::total_cmp).1)
}

fn levels(slices: &[f32]) -> Vec<u8> {
    let quiet = percentile(&mut slices.to_vec(), 0.10).unwrap_or(0.0);
    let background = (quiet * 2.0).clamp(SILENCE, LOUDEST_NOISE);
    let mut heard: Vec<f32> = slices.iter().copied().filter(|v| *v > background).collect();
    let Some(loud) = percentile(&mut heard, 0.90) else {
        return vec![0; slices.len()];
    };
    let floor = background.min(loud / 10.0).max(SILENCE);
    let top = loud.max(QUIETEST_TOP);
    slices
        .iter()
        .map(|v| {
            let x = ((v - floor) / (top - floor)).clamp(0.0, 1.0);
            (x.powf(CURVE) * 255.0).round() as u8
        })
        .collect()
}

fn on_clip_clock(mut peaks: Vec<u8>, shift_ms: i64, clip_ms: u32) -> Vec<u8> {
    let slices = (shift_ms as f64 / SLICE_MS).round() as i64;
    let room = match clip_ms {
        0 => usize::MAX,
        ms => (ms as f64 / SLICE_MS).ceil() as usize,
    };
    if slices < 0 {
        peaks.drain(..peaks.len().min(slices.unsigned_abs() as usize));
    } else if !peaks.is_empty() {
        let lead = (slices as usize).min(room);
        peaks.splice(0..0, std::iter::repeat_n(0, lead));
    }
    peaks.truncate(room);
    peaks
}

#[cfg(test)]
#[path = "peaks_tests.rs"]
mod tests;
