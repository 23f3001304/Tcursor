use crate::process::proc::{ffcmd, tmp_sibling};
use crate::process::worker::Worker;
use anyhow::{anyhow, Context, Result};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::export::pipeline::audio_segments::{segment_chain, AudioSeg};
use crate::export::pipeline::ffio::probe_duration;
use crate::export::settings::Format;
use crate::session::paths::ProjectPaths;

pub struct Sound<'a> {
    pub paths: &'a ProjectPaths,
    pub format: Format,
    pub mic_shift_ms: i64,
    pub sys_shift_ms: i64,
    pub mic_vol: f32,
    pub sys_vol: f32,
    pub out_dur_ms: u64,
    pub segs: &'a [AudioSeg],
    // The sounds that were added to the film, already on its clock.
    pub film: Option<&'a Path>,
}

// The sound, being made while the pictures are drawn.
pub struct SoundJob {
    worker: Worker,
    file: PathBuf,
}

impl Drop for SoundJob {
    fn drop(&mut self) {
        self.worker.stop();
        std::fs::remove_file(&self.file).ok();
    }
}

impl Sound<'_> {
    // The job, or none for a silent video, and what had to be left out of it.
    pub fn start(&self) -> Result<(Option<SoundJob>, Vec<String>)> {
        let (mic, system) = (self.paths.mic(), self.paths.system());
        let (mut tracks, mut left_out) = (Vec::new(), Vec::new());
        for (path, shift_ms, vol, name) in [
            (&mic, self.mic_shift_ms, self.mic_vol, "microphone"),
            (&system, self.sys_shift_ms, self.sys_vol, "computer"),
        ] {
            if !self.format.supports_audio() || !path.exists() {
                continue;
            }
            if probe_duration(path).unwrap_or(0.0) > 0.0 {
                tracks.push(AudioTrack {
                    path,
                    shift_ms,
                    vol,
                });
            } else {
                left_out.push(format!(
                    "The {name} sound could not be read, so the video is without it."
                ));
            }
        }
        let film = self.film.filter(|_| self.format.supports_audio());
        if tracks.is_empty() && film.is_none() {
            return Ok((None, left_out));
        }
        let ext = self.format.extension();
        let file = self.paths.folder.join(format!("tmp_export_sound.{ext}"));
        let codec = self.format.audio_codec();
        let mut cmd = ffcmd("ffmpeg");
        cmd.args(["-y", "-v", "error"])
            .args(sound_args(
                &tracks,
                codec,
                self.out_dur_ms,
                &file,
                self.segs,
                film,
            ))
            .stdin(Stdio::null());
        let worker = Worker::start("the sound", &mut cmd)?;
        Ok((Some(SoundJob { worker, file }), left_out))
    }
}

pub fn join(
    tmp: &Path,
    sound: Option<SoundJob>,
    paths: &ProjectPaths,
    format: Format,
) -> Result<()> {
    let final_path = paths.folder.join(format!("final.{}", format.extension()));
    if sound.is_none() && format != Format::Mp4 {
        return replace(tmp, &final_path);
    }
    let sound = sound
        .map(|mut s| s.worker.finish().map(|()| s))
        .transpose()?;
    let part = tmp_sibling(&final_path);
    let args = join_args(tmp, sound.as_ref().map(|s| s.file.as_path()), format, &part);
    if let Err(e) = run_ffmpeg(&args).and_then(|()| replace(&part, &final_path)) {
        std::fs::remove_file(&part).ok();
        // The picture alone is already a whole video: only its quick start is lost.
        return match sound {
            Some(_) => Err(e),
            None => replace(tmp, &final_path),
        };
    }
    std::fs::remove_file(tmp).ok();
    Ok(())
}

fn join_args(tmp: &Path, sound: Option<&Path>, format: Format, out: &Path) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec!["-i".into(), tmp.into()];
    if let Some(sound) = sound {
        args.extend(["-i".into(), sound.into()]);
        args.extend(["-map", "0:v", "-map", "1:a"].map(OsString::from));
    }
    args.extend(["-c", "copy"].map(OsString::from));
    if format == Format::Mp4 {
        args.extend(["-movflags", "+faststart"].map(OsString::from));
    }
    args.push(out.into());
    args
}

// INVARIANT: the last good export is only ever replaced by a finished one.
fn replace(from: &Path, final_path: &Path) -> Result<()> {
    std::fs::rename(from, final_path).with_context(|| {
        format!(
            "could not write {} (is it open in a player?)",
            final_path.display()
        )
    })
}

// Each of the two is under full by itself. This keeps their sum there, and changes nothing below it.
const TOGETHER: &str = "alimiter=limit=0.87:level=disabled:attack=5:release=80";

struct AudioTrack<'a> {
    path: &'a Path,
    shift_ms: i64,
    vol: f32,
}

fn sound_args(
    tracks: &[AudioTrack],
    acodec: &str,
    out_dur_ms: u64,
    out: &Path,
    segs: &[AudioSeg],
    film: Option<&Path>,
) -> Vec<OsString> {
    let mut args: Vec<OsString> = Vec::new();
    for t in tracks {
        args.extend(offset_args(t.shift_ms.min(0)));
        args.push("-i".into());
        args.push(t.path.as_os_str().to_os_string());
    }
    if let Some(film) = film {
        args.extend(["-i".into(), film.into()]);
    }
    let done = if film.is_some() { "[r]" } else { "[a]" };
    let chain = segment_chain("[x]", segs, done);
    let end = if chain.is_some() { "[x]" } else { done };
    let mut filter = match tracks {
        [] => "[0:a]anull[a]".into(),
        [mic, system] => format!(
            "[0:a]{}[m];[1:a]{}[s];[m][s]amix=inputs=2:normalize=0{end}",
            level(mic),
            level(system),
        ),
        _ => format!("[0:a]{}{end}", level(&tracks[0])),
    };
    if let (Some(c), false) = (&chain, tracks.is_empty()) {
        filter.push(';');
        filter.push_str(c);
    }
    if film.is_some() && !tracks.is_empty() {
        filter.push_str(&format!(
            ";[r][{}:a]amix=inputs=2:normalize=0:duration=longest,{TOGETHER}[a]",
            tracks.len()
        ));
    }
    let secs = format!("{:.3}", out_dur_ms as f64 / 1000.0);
    args.extend(["-filter_complex", &filter, "-map", "[a]"].map(OsString::from));
    args.extend(["-c:a", acodec, "-t", &secs].map(OsString::from));
    args.push(out.as_os_str().to_os_string());
    args
}

fn level(t: &AudioTrack) -> String {
    let delay = if t.shift_ms > 0 {
        format!("adelay={}:all=1,", t.shift_ms)
    } else {
        String::new()
    };
    format!("{delay}volume={}", t.vol)
}

pub(crate) fn add_offset(c: &mut Command, shift_ms: i64) {
    c.args(offset_args(shift_ms));
}

fn offset_args(shift_ms: i64) -> Vec<OsString> {
    if shift_ms > 0 {
        vec![
            "-itsoffset".into(),
            format!("{:.3}", shift_ms as f64 / 1000.0).into(),
        ]
    } else if shift_ms < 0 {
        vec![
            "-ss".into(),
            format!("{:.3}", (-shift_ms) as f64 / 1000.0).into(),
        ]
    } else {
        vec![]
    }
}

fn run_ffmpeg(args: &[OsString]) -> Result<()> {
    let out = ffcmd("ffmpeg")
        .args(["-y", "-v", "error"])
        .args(args)
        .stdin(Stdio::null())
        .output()
        .context("spawn ffmpeg (mux)")?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        let why = why.trim();
        return Err(anyhow!("adding the sound failed ({}): {why}", out.status));
    }
    Ok(())
}

#[cfg(test)]
#[path = "audio_film_tests.rs"]
mod film_tests;
#[cfg(test)]
#[path = "audio_sync_tests.rs"]
mod sync_tests;
#[cfg(test)]
#[path = "audio_mux_tests.rs"]
mod tests;
