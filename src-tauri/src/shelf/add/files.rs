use crate::process::proc::ffcmd;
use crate::shelf::{image, Asset, Kind, CLEAR, FRAMES, FULL, PICTURE, THUMB};
use std::path::Path;
use std::process::Stdio;

const LARGE: u32 = 2400;
const LARGE_MOVING: u32 = 1080;
const MOST_SECS: u32 = 12;
// Film without see-through parts takes a tenth of the room, so more of it is kept, and as large as a video is.
const LARGE_FILM: u32 = 1920;
const MOST_FILM_SECS: u32 = 30;
const MOST_FPS: f32 = 30.0;

fn drawn(from: &Path, codec: Option<&str>, vf: &str, more: &[&str], to: &Path) -> bool {
    let mut c = ffcmd("ffmpeg");
    c.args(["-v", "error", "-y"]);
    if let Some(codec) = codec {
        c.args(["-c:v", codec]);
    }
    c.arg("-i")
        .arg(from)
        .args(["-an", "-vf", vf])
        .args(more)
        .arg(to);
    let done = c.stdin(Stdio::null()).stderr(Stdio::null()).status();
    done.is_ok_and(|s| s.success())
}

fn no_larger(side: u32) -> String {
    format!("scale='min({side},iw)':'min({side},ih)':force_original_aspect_ratio=decrease")
}

fn size(file: &Path) -> Option<[f32; 2]> {
    image::size(file).map(|s| s.map(|v| v as f32))
}

fn thumb(dir: &Path, of: &Path) {
    drawn(
        of,
        None,
        &no_larger(320),
        &["-pix_fmt", "rgba", "-frames:v", "1"],
        &dir.join(THUMB),
    );
}

fn told(file: &Path, about: &str) -> String {
    let mut c = ffcmd("ffprobe");
    c.args(["-v", "error", "-select_streams", "v:0", "-show_entries"])
        .args([&format!("stream={about}"), "-of", "csv=p=0"])
        .arg(file);
    let out = c.stdin(Stdio::null()).stderr(Stdio::null()).output();
    let said = out.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    said.unwrap_or_default()
}

// Whether every point of it is covered. A GIF and a WebM may have holes that only show in a later frame.
fn covered(file: &Path, ext: &str) -> bool {
    let format = told(file, "pix_fmt");
    let clear = ["a", "rgba", "bgra", "argb", "abgr", "pal8", "ya8", "ya16"];
    let first = format.split([',', '\n']).next().unwrap_or_default().trim();
    let holes = clear.contains(&first) || first.starts_with("yuva") || first.starts_with("gbrap");
    ["mp4", "mov"].contains(&ext) && !first.is_empty() && !holes
}

fn rate(file: &Path) -> f32 {
    let said = told(file, "avg_frame_rate");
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
    let one = ["-pix_fmt", "rgba", "-frames:v", "1"];
    let done = drawn(src, None, &no_larger(LARGE), &one, &to);
    a.kind = Kind::Picture;
    a.size = size(&to)
        .filter(|_| done)
        .ok_or("This file holds no picture that can be read.")?;
    thumb(dir, &to);
    Ok(())
}

pub fn moving(dir: &Path, src: &Path, ext: &str, a: &mut Asset) -> Result<(), String> {
    let (all, fps) = (dir.join(FRAMES), rate(src));
    std::fs::create_dir_all(&all).map_err(|e| e.to_string())?;
    let full = covered(src, ext);
    let (large, secs, kept) = match full {
        true => (LARGE_FILM, MOST_FILM_SECS, FULL),
        false => (LARGE_MOVING, MOST_SECS, CLEAR),
    };
    let (vf, secs) = (format!("fps={fps},{}", no_larger(large)), secs.to_string());
    let how: &[&str] = match full {
        true => &["-t", &secs, "-pix_fmt", "yuvj420p", "-q:v", "4"],
        false => &["-t", &secs, "-pix_fmt", "rgba"],
    };
    // A WebM keeps its see-through parts beside the picture, and only this decoder reads them.
    let codecs: &[Option<&str>] = match ext {
        "webm" => &[Some("libvpx-vp9"), None],
        _ => &[None],
    };
    let to = all.join(format!("%04d.{kept}"));
    let done = codecs.iter().any(|c| drawn(src, *c, &vf, how, &to));
    let count = std::fs::read_dir(&all).map_or(0, |d| d.count());
    let first = all.join(format!("0001.{kept}"));
    a.kind = Kind::Moving;
    a.size = size(&first)
        .filter(|_| done)
        .ok_or("This file holds no picture that can be read.")?;
    (a.frames, a.fps) = (count as u32, fps);
    thumb(dir, &first);
    if count == 1 {
        a.kind = Kind::Picture;
        still(dir, &first, a)?;
        let _ = std::fs::remove_dir_all(&all);
    }
    Ok(())
}
