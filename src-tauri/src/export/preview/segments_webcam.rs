use std::path::{Path, PathBuf};

use crate::export::pipeline::ffio::{length_ms, probe_dims};
use crate::process::proc::{ffcmd_bg, tmp_sibling};
use crate::session::paths::ProjectPaths;
use crate::session::record::webcam_segments::webcam_segment_name;
use crate::session::sync::SyncLog;

const MERGE_FPS: u32 = 30;
const KEPT: &str = "segments";
const LEAST_LEAD_MS: u64 = 20;
// A joined file this much too long or short was made from wrong lengths and is made again.
const OFF_MS: u64 = 1000;

#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub file: String,
    pub start_ms: u64,
    pub dur_ms: u64,
    pub w: u32,
    pub h: u32,
}

pub fn gaps(parts: &[Part]) -> Vec<u64> {
    let mut out = Vec::with_capacity(parts.len());
    let mut end = 0u64;
    for (i, p) in parts.iter().enumerate() {
        out.push(if i == 0 {
            0
        } else {
            p.start_ms.saturating_sub(end)
        });
        end = p.start_ms.max(end) + p.dur_ms;
    }
    out
}

pub fn merge_args(parts: &[Part], out: &Path) -> Option<Vec<String>> {
    if parts.len() < 2 {
        return None;
    }
    let (w, h) = (parts[0].w.max(2), parts[0].h.max(2));
    let gaps = gaps(parts);
    let mut graph = String::new();
    let mut order = String::new();
    let mut n = parts.len();
    for i in 0..parts.len() {
        if gaps[i] > 0 {
            n += 1;
            graph.push_str(&format!(
                "color=c=black:size={w}x{h}:rate={MERGE_FPS}:duration={:.3},format=yuv420p,setsar=1[g{i}];", ms(gaps[i])));
            order.push_str(&format!("[g{i}]"));
        }
        // The first camera started a moment after the take did: its first picture stands until then.
        let hold = match parts[i].start_ms {
            lead if i == 0 && lead > 0 => {
                format!("tpad=start_mode=clone:start_duration={:.3},", ms(lead))
            }
            _ => String::new(),
        };
        graph.push_str(&format!(
            "[{i}:v]{hold}scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2,setsar=1,fps={MERGE_FPS},format=yuv420p[v{i}];"));
        order.push_str(&format!("[v{i}]"));
    }
    graph.push_str(&format!("{order}concat=n={n}:v=1:a=0[out]"));
    let mut args: Vec<String> = vec!["-v".into(), "error".into(), "-y".into()];
    for p in parts {
        args.push("-i".into());
        args.push(p.file.clone());
    }
    args.extend([
        "-filter_complex".into(),
        graph,
        "-map".into(),
        "[out]".into(),
        "-an".into(),
        "-c:v".into(),
        "libvpx-vp9".into(),
        "-b:v".into(),
        "0".into(),
        "-crf".into(),
        "32".into(),
        "-row-mt".into(),
        "1".into(),
        "-deadline".into(),
        "realtime".into(),
        "-cpu-used".into(),
        "6".into(),
        out.to_string_lossy().into_owned(),
    ]);
    Some(args)
}

fn ms(v: u64) -> f64 {
    v as f64 / 1000.0
}

fn parts_in(folder: &Path, sync: &SyncLog) -> Vec<Part> {
    let first = webcam_segment_name(None);
    let started = sync.webcam_segments.iter().find(|s| s.path == first);
    let mut wanted = vec![(first.clone(), started.map_or(0, |s| s.start_ms))];
    let later = sync.webcam_segments.iter().filter(|s| s.path != first);
    wanted.extend(later.map(|s| (s.path.clone(), s.start_ms)));
    let on_disk = |(name, start_ms): (String, u64)| {
        let file = folder.join(name);
        let (w, h) = probe_dims(&file).ok()?;
        Some(Part {
            dur_ms: length_ms(&file),
            file: file.to_string_lossy().into_owned(),
            start_ms,
            w,
            h,
        })
    };
    wanted.into_iter().filter_map(on_disk).collect()
}

fn whole_ms(parts: &[Part]) -> u64 {
    let end = |end: u64, p: &Part| p.start_ms.max(end) + p.dur_ms;
    parts.iter().fold(0, end)
}

pub fn merge_webcam_segments(paths: &ProjectPaths, sync: &SyncLog) -> Result<(), String> {
    if sync.webcam_segments.is_empty() {
        return Ok(());
    }
    let (out, kept) = (paths.webcam(), paths.folder.join(KEPT));
    if kept.join(webcam_segment_name(None)).exists() {
        return join_again(&out, &parts_in(&kept, sync));
    }
    let parts = parts_in(&paths.folder, sync);
    match parts.as_slice() {
        [] => return Ok(()),
        [one] if one.start_ms < LEAST_LEAD_MS => return Ok(()),
        _ => {}
    }
    let tmp = tmp_sibling(&out);
    run(&parts, &tmp)?;
    std::fs::create_dir_all(&kept).map_err(|e| e.to_string())?;
    for p in &parts {
        let src = PathBuf::from(&p.file);
        if let Some(name) = src.file_name() {
            let _ = std::fs::rename(&src, kept.join(name));
        }
    }
    std::fs::rename(&tmp, &out).map_err(|e| e.to_string())
}

fn join_again(out: &Path, parts: &[Part]) -> Result<(), String> {
    if parts.len() < 2 || length_ms(out).abs_diff(whole_ms(parts)) < OFF_MS {
        return Ok(());
    }
    let tmp = tmp_sibling(out);
    run(parts, &tmp)?;
    std::fs::rename(&tmp, out).map_err(|e| e.to_string())
}

fn run(parts: &[Part], tmp: &Path) -> Result<(), String> {
    let args = merge_args(parts, tmp).unwrap_or_else(|| lead_args(&parts[0], tmp));
    let status = ffcmd_bg("ffmpeg")
        .args(&args)
        .status()
        .map_err(|e| e.to_string())?;
    if !status.success() {
        let _ = std::fs::remove_file(tmp);
        return Err(format!("webcam merge failed ({} segments)", parts.len()));
    }
    Ok(())
}

// One camera: every picture but the first moves later, without encoding anything again.
fn lead_args(part: &Part, out: &Path) -> Vec<String> {
    let late = ms(part.start_ms);
    let shift = format!("setts=ts=if(eq(N\\,0)\\,PTS\\,PTS+{late:.3}/TB)");
    let mut args: Vec<String> = ["-v", "error", "-y", "-i"].map(String::from).into();
    args.push(part.file.clone());
    args.extend(["-c", "copy", "-an", "-bsf:v"].map(String::from));
    args.push(shift);
    args.push(out.to_string_lossy().into_owned());
    args
}

#[cfg(test)]
#[path = "segments_webcam_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "segments_webcam_raw_tests.rs"]
mod raw_tests;
