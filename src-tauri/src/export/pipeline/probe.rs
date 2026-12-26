use crate::export::color::{matrix_of, Matrix};
use crate::process::proc::ffcmd;
use anyhow::{anyhow, Context, Result};
use std::path::Path;
use std::process::Stdio;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VideoInfo {
    pub w: u32,
    pub h: u32,
    pub matrix: Matrix,
}

pub fn probe_video(video: &Path) -> Result<VideoInfo> {
    let out = ffcmd("ffprobe")
        .args(["-v", "error", "-select_streams", "v:0", "-show_entries"])
        .arg("stream=width,height,codec_name,color_space:stream_tags=encoder")
        .args(["-of", "default=nw=1"])
        .arg(video)
        .stderr(Stdio::null())
        .output()
        .context("spawn ffprobe (video)")?;
    read_info(&String::from_utf8_lossy(&out.stdout))
        .ok_or_else(|| anyhow!("ffprobe found no video stream in {video:?}"))
}

fn read_info(text: &str) -> Option<VideoInfo> {
    let of = |key: &str| {
        text.lines()
            .find_map(|l| l.trim().strip_prefix(key)?.strip_prefix('='))
            .unwrap_or("")
    };
    let (w, h) = (of("width").parse().ok()?, of("height").parse().ok()?);
    let matrix = matrix_of(of("color_space"), of("codec_name"), of("TAG:encoder"), h);
    Some(VideoInfo { w, h, matrix })
}

#[cfg(test)]
#[path = "probe_tests.rs"]
mod tests;
