use crate::process::proc::ffcmd;
use crate::shelf::{Asset, Kind, FRAMES, PICTURE, THUMB};
use std::path::Path;
use std::process::Stdio;

const LARGE: u32 = 2400;
const LARGE_MOVING: u32 = 1080;
const MOST_SECS: u32 = 12;
const MOST_FPS: f32 = 30.0;

fn drawn(from: &Path, codec: Option<&str>, vf: &str, more: &[&str], to: &Path) -> bool {
    let mut c = ffcmd("ffmpeg");
    c.args(["-v", "error", "-y"]);
    if let Some(codec) = codec {
        c.args(["-c:v", codec]);
    }
    c.arg("-i")
        .arg(from)
        .args(["-an", "-vf", vf, "-pix_fmt", "rgba"])
        .args(more)
        .arg(to);
    let done = c.stdin(Stdio::null()).stderr(Stdio::null()).status();
    done.is_ok_and(|s| s.success())
}

fn no_larger(side: u32) -> String {
    format!("scale='min({side},iw)':'min({side},ih)':force_original_aspect_ratio=decrease")
}

fn png_size(file: &Path) -> Option<[f32; 2]> {
    let mut head = [0u8; 32];
    std::io::Read::read_exact(&mut std::fs::File::open(file).ok()?, &mut head).ok()?;
    let (w, h) = crate::export::pipeline::ffio::png_dims(&head)?;
    Some([w as f32, h as f32])
}

fn thumb(dir: &Path, of: &Path) {
    drawn(
        of,
        None,
        &no_larger(320),
        &["-frames:v", "1"],
        &dir.join(THUMB),
    );
}

fn rate(file: &Path) -> f32 {
    let mut c = ffcmd("ffprobe");
    c.args([
        "-v",
        "error",
        "-select_streams",
        "v:0",
        "-show_entries",
        "stream=avg_frame_rate",
        "-of",
        "csv=p=0",
    ]);
    let out = c
        .arg(file)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    let said = out.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    let said = said.unwrap_or_default();
    let (a, b) = said.split_once('/').unwrap_or((&said, "1"));
    let fps = a.parse::<f32>().unwrap_or(0.0) / b.trim_matches(',').parse::<f32>().unwrap_or(1.0);
    if fps.is_finite() && fps >= 1.0 {
        fps.min(MOST_FPS)
    } else {
        24.0
    }
}

pub fn still(dir: &Path, src: &Path, a: &mut Asset) -> Result<(), String> {
    let to = dir.join(PICTURE);
    let done = drawn(src, None, &no_larger(LARGE), &["-frames:v", "1"], &to);
    a.kind = Kind::Picture;
    a.size = png_size(&to)
        .filter(|_| done)
        .ok_or("This file holds no picture that can be read.")?;
    thumb(dir, &to);
    Ok(())
}

pub fn moving(dir: &Path, src: &Path, ext: &str, a: &mut Asset) -> Result<(), String> {
    let (all, fps) = (dir.join(FRAMES), rate(src));
    std::fs::create_dir_all(&all).map_err(|e| e.to_string())?;
    let vf = format!("fps={fps},{}", no_larger(LARGE_MOVING));
    let secs = MOST_SECS.to_string();
    // A WebM keeps its see-through parts beside the picture, and only this decoder reads them.
    let codecs: &[Option<&str>] = match ext {
        "webm" => &[Some("libvpx-vp9"), None],
        _ => &[None],
    };
    let to = all.join("%04d.png");
    let done = codecs
        .iter()
        .any(|c| drawn(src, *c, &vf, &["-t", &secs], &to));
    let count = std::fs::read_dir(&all).map_or(0, |d| d.count());
    let first = all.join("0001.png");
    a.kind = Kind::Moving;
    a.size = png_size(&first)
        .filter(|_| done)
        .ok_or("This file holds no picture that can be read.")?;
    (a.frames, a.fps) = (count as u32, fps);
    thumb(dir, &first);
    if count == 1 {
        a.kind = Kind::Picture;
        std::fs::rename(&first, dir.join(PICTURE)).map_err(|e| e.to_string())?;
        let _ = std::fs::remove_dir_all(&all);
    }
    Ok(())
}
