use super::times::Levels;
use crate::process::proc::{ffcmd, tmp_sibling};
use crate::sound::dsp::filter::gain;
use crate::sound::dsp::level::{limit::limit, loud::loudness};
use crate::sound::dsp::stereo::Stereo;
use crate::sound::RATE;
use std::io::{Read, Write};
use std::path::Path;
use std::process::Stdio;

// How loud a narration is, in LUFS, heard from both sides as the film plays it.
pub const LOUD: f32 = -16.0;
const MOST_DB: f32 = -1.5;
// What stays of the silence before the first and after the last sound, and how it fades, in ms.
const LEAD: u32 = 30;
const TAIL: u32 = 80;
const FADE: u32 = 8;

pub fn samples(ms: u32) -> usize {
    (ms as u64 * RATE as u64 / 1000) as usize
}

pub fn ms(samples: usize) -> u32 {
    (samples as u64 * 1000 / RATE as u64) as u32
}

// Any sound file as one channel of 48 kHz, played faster or slower at the same pitch.
pub fn read(file: &[u8], pace: f32) -> Result<Vec<f32>, String> {
    let bad = |e: String| format!("What was said could not be read: {e}");
    let mut c = ffcmd("ffmpeg");
    c.args(["-v", "error", "-i", "pipe:0"]);
    if pace != 1.0 {
        c.args(["-af", &format!("atempo={pace}")]);
    }
    c.args([
        "-f",
        "f32le",
        "-ac",
        "1",
        "-ar",
        &RATE.to_string(),
        "pipe:1",
    ]);
    c.stdin(Stdio::piped()).stdout(Stdio::piped());
    c.stderr(Stdio::null());
    let mut run = c.spawn().map_err(|e| bad(e.to_string()))?;
    let (mut to, file) = (run.stdin.take(), file.to_vec());
    // INVARIANT: written beside the reading, or both programs wait for each other.
    let writes = std::thread::spawn(move || to.take().map(|mut t| t.write_all(&file)));
    let mut out = Vec::new();
    let got = run.stdout.take().map(|mut s| s.read_to_end(&mut out));
    let done = run.wait().map_err(|e| bad(e.to_string()))?;
    let _ = writes.join();
    if !done.success() || !matches!(got, Some(Ok(_))) || out.len() < 4 {
        return Err(bad("it is no sound".into()));
    }
    let own = out.chunks_exact(4);
    Ok(own
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect())
}

// A sentence that is kept, as it was written here.
pub fn kept(path: &Path) -> Result<Vec<f32>, String> {
    let bad = |e: hound::Error| format!("What was said could not be read: {e}");
    let all = hound::WavReader::open(path).map_err(bad)?;
    let all = all.into_samples::<i16>();
    all.map(|v| v.map(|v| v as f32 / 32_767.0).map_err(bad))
        .collect()
}

pub fn write(x: &[f32], path: &Path) -> Result<(), String> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let tmp = tmp_sibling(path);
    let run = || -> Result<(), String> {
        let folder = path.parent().unwrap_or(path);
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        let mut w = hound::WavWriter::create(&tmp, spec).map_err(|e| e.to_string())?;
        for v in x {
            let v = (v.clamp(-1.0, 1.0) * 32_767.0).round() as i16;
            w.write_sample(v).map_err(|e| e.to_string())?;
        }
        w.finalize().map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    };
    run().map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("What was said could not be kept: {e}")
    })
}

// Without the silence around it, and how many ms went at the beginning.
pub fn trimmed(x: &[f32]) -> (Vec<f32>, u32) {
    let (first, last) = Levels::of(x).span();
    let from = first.saturating_sub(LEAD);
    let to = samples(last + TAIL).min(x.len());
    let mut out = x[samples(from).min(to)..to].to_vec();
    let n = samples(FADE).min(out.len());
    let end = out.len();
    for i in 0..n {
        let g = i as f32 / n as f32;
        out[i] *= g;
        out[end - 1 - i] *= g;
    }
    (out, from)
}

// As loud as every narration, without a peak that is cut off.
pub fn levelled(x: Vec<f32>) -> Vec<f32> {
    let mut both = Stereo { l: x.clone(), r: x };
    both.gain(gain(LOUD - loudness(&both)));
    limit(&mut both, gain(MOST_DB));
    // Holding the peaks back takes a little of the loudness away.
    both.gain(gain((LOUD - loudness(&both)).clamp(0.0, 1.0)));
    limit(&mut both, gain(MOST_DB));
    both.l
}

#[cfg(test)]
#[path = "ready_tests.rs"]
mod tests;
