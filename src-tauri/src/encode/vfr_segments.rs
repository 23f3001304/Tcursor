use crate::capture::frame::Frame;
use crate::encode::ffmpeg_encoder::FfmpegFrameSink;
use crate::encode::frame_sink::FrameSink;
use crate::encode::pieces::drop_broken_end;
use crate::process::proc::ffcmd;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Stdio;

pub struct Part {
    pub path: PathBuf,
    pub first_ms: Option<u64>,
}

pub fn part_path(out: &Path, n: usize) -> PathBuf {
    let stem = out
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let ext = out
        .extension()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "mp4".into());
    out.with_file_name(format!("{stem}.part{n}.{ext}"))
}

fn quote(p: &Path) -> String {
    p.to_string_lossy()
        .replace('\\', "/")
        .replace('\'', "'\\''")
}

pub fn concat_list(parts: &[Part]) -> String {
    let mut out = String::new();
    for (i, p) in parts.iter().enumerate() {
        out.push_str(&format!("file '{}'\n", quote(&p.path)));
        if let (Some(a), Some(b)) = (p.first_ms, parts.get(i + 1).and_then(|n| n.first_ms)) {
            let ms = b.saturating_sub(a);
            out.push_str(&format!("duration {}.{:03}\n", ms / 1000, ms % 1000));
        }
    }
    out
}

pub struct VfrSegments {
    sink: Option<FfmpegFrameSink>,
    out: PathBuf,
    parts: Vec<Part>,
    width: u32,
    height: u32,
}

fn even(f: &Frame) -> (u32, u32) {
    ((f.width & !1).max(2), (f.height & !1).max(2))
}

fn placed(f: &Frame, width: u32, height: u32) -> Frame {
    let mut bgra = vec![0u8; width as usize * height as usize * 4];
    let (from, to) = (f.width as usize * 4, width as usize * 4);
    let n = from.min(to).max(1);
    for (dst, src) in bgra
        .chunks_exact_mut(to.max(1))
        .zip(f.bgra.chunks_exact(from.max(1)))
    {
        dst[..n].copy_from_slice(&src[..n]);
    }
    Frame {
        width,
        height,
        bgra,
        ts: f.ts,
    }
}

impl VfrSegments {
    fn reopen(&mut self, (width, height): (u32, u32)) -> io::Result<()> {
        if let Some(s) = self.sink.take() {
            let _ = Box::new(s).finish();
        }
        let path = self.parts.last().map_or(&self.out, |p| &p.path);
        self.sink = Some(FfmpegFrameSink::new_vfr(
            &path.to_string_lossy(),
            width,
            height,
        )?);
        (self.width, self.height) = (width, height);
        Ok(())
    }

    pub fn new(out_path: &str, width: u32, height: u32) -> io::Result<Self> {
        let out = PathBuf::from(out_path);
        let sink = FfmpegFrameSink::new_vfr(out_path, width, height)?;
        Ok(Self {
            sink: Some(sink),
            out: out.clone(),
            parts: vec![Part {
                path: out,
                first_ms: None,
            }],
            width,
            height,
        })
    }

    fn close_current(&mut self) -> io::Result<()> {
        let Some(s) = self.sink.take() else {
            return Ok(());
        };
        let finished = Box::new(s).finish();
        if self.parts.last().is_some_and(|p| p.first_ms.is_none()) {
            if let Some(p) = self.parts.pop() {
                let _ = std::fs::remove_file(&p.path);
            }
            return Ok(());
        }
        finished
    }
}

fn join_parts(out: &Path, parts: &[Part]) -> io::Result<()> {
    let list = out.with_extension("parts.txt");
    std::fs::write(&list, concat_list(parts))?;
    let joined = out.with_extension("joined.mp4");
    let status = ffcmd("ffmpeg")
        .args([
            "-y",
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "concat",
            "-safe",
            "0",
            "-i",
        ])
        .arg(&list)
        .args(["-c", "copy"])
        .arg(&joined)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    let _ = std::fs::remove_file(&list);
    if !status.success() {
        let _ = std::fs::remove_file(&joined);
        return Err(io::Error::other(format!(
            "joining {} recording segments failed ({status}); video.mp4 holds only the span before the first pause",
            parts.len())));
    }
    std::fs::rename(&joined, out)?;
    for p in parts.iter().skip(1) {
        let _ = std::fs::remove_file(&p.path);
    }
    Ok(())
}

fn pictures(video: &Path) -> Option<usize> {
    let count = ffcmd("ffprobe")
        .args(["-v", "error", "-count_packets", "-select_streams", "v:0"])
        .args(["-show_entries", "stream=nb_read_packets"])
        .args(["-of", "default=nk=1:nw=1"])
        .arg(video)
        .output()
        .ok()?;
    let count = String::from_utf8_lossy(&count.stdout).trim().parse().ok();
    count.filter(|n| *n > 0)
}

// Makes one ordinary file of what a take that was cut off left behind. `frames` are the times of
// all its pictures. A part that cannot be read, the one just begun, is left where it is.
pub fn join_left(out: &Path, frames: &[u64]) -> io::Result<()> {
    let later = (1..).map(|n| part_path(out, n)).take_while(|p| p.is_file());
    let (mut parts, mut before) = (Vec::new(), 0);
    for path in std::iter::once(out.to_path_buf()).chain(later) {
        let whole = drop_broken_end(&path).ok().and_then(|()| pictures(&path));
        let Some(count) = whole else {
            break;
        };
        let first_ms = frames.get(before).copied();
        parts.push(Part { path, first_ms });
        before += count;
    }
    if parts.is_empty() {
        return Ok(());
    }
    join_parts(out, &parts)
}

impl FrameSink for VfrSegments {
    fn push(&mut self, f: &Frame) -> io::Result<bool> {
        // INVARIANT: the size given to `new` is an estimate (a window's invisible borders are in
        // it), so the first real frame decides the size of the whole file.
        let first = self.parts.len() == 1 && self.parts[0].first_ms.is_none();
        if first && even(f) != (self.width, self.height) {
            self.reopen(even(f))?;
        }
        let Some(s) = self.sink.as_mut() else {
            return Err(io::Error::new(
                io::ErrorKind::NotConnected,
                "the video encoder is not running",
            ));
        };
        let written = if (f.width, f.height) == (self.width, self.height) {
            s.push(f)?
        } else {
            s.push(&placed(f, self.width, self.height))?
        };
        if written {
            if let Some(p) = self.parts.last_mut() {
                p.first_ms.get_or_insert(f.ts.0);
            }
        }
        Ok(written)
    }

    fn split(&mut self) -> io::Result<()> {
        self.close_current()?;
        let next = part_path(&self.out, self.parts.len());
        self.sink = Some(FfmpegFrameSink::new_vfr(
            &next.to_string_lossy(),
            self.width,
            self.height,
        )?);
        self.parts.push(Part {
            path: next,
            first_ms: None,
        });
        Ok(())
    }

    fn finish(mut self: Box<Self>) -> io::Result<()> {
        self.close_current()?;
        match self.parts.len() {
            0 => Ok(()),
            1 if self.parts[0].path != self.out => std::fs::rename(&self.parts[0].path, &self.out),
            1 => Ok(()),
            _ => join_parts(&self.out, &self.parts),
        }
    }
}

#[cfg(test)]
#[path = "vfr_segments_tests.rs"]
mod tests;
