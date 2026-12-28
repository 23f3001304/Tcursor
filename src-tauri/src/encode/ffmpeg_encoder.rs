use crate::capture::frame::Frame;
use crate::encode::frame_sink::FrameSink;
use crate::process::proc::ffcmd;
use std::io::Write;
use std::process::{Child, Stdio};
use std::sync::OnceLock;

const BT709: [&str; 10] = [
    "-vf",
    "scale=out_color_matrix=bt709:out_range=tv,setparams=color_primaries=bt709:color_trc=bt709",
    "-colorspace",
    "bt709",
    "-color_primaries",
    "bt709",
    "-color_trc",
    "bt709",
    "-color_range",
    "tv",
];

pub struct FfmpegFrameSink {
    child: Child,
    width: u32,
    height: u32,
    warned: bool,
}

fn write_or_skip(
    w: &mut dyn Write,
    f: &Frame,
    expected: (u32, u32),
    warned: &mut bool,
) -> std::io::Result<bool> {
    if (f.width, f.height) != expected {
        if !*warned {
            eprintln!(
                "ffmpeg sink: frame {}x{} != expected {}x{}, skipping (window resized mid-record?)",
                f.width, f.height, expected.0, expected.1
            );
            *warned = true;
        }
        return Ok(false);
    }
    w.write_all(&f.bgra)?;
    Ok(true)
}

fn probe_encoder(encoder: &str, (w, h): (u32, u32)) -> bool {
    ffcmd("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            &format!("color=c=black:s={w}x{h}:d=1"),
            "-frames:v",
            "1",
            "-c:v",
            encoder,
            "-pix_fmt",
            "yuv420p",
            "-f",
            "null",
            "-",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

const SMALL: (u32, u32) = (320, 240);

// Every hardware encoder takes a picture up to this size. Past it some refuse, and only at the start
// of an export, so a larger one is tried out first.
const SAFE: (u32, u32) = (4096, 2304);

pub(crate) fn h264_encoder_for(size: (u32, u32)) -> &'static str {
    let usual = h264_encoder();
    let safe = size.0 <= SAFE.0 && size.1 <= SAFE.1;
    if safe || usual == "libx264" || probe_encoder(usual, size) {
        usual
    } else {
        "libx264"
    }
}

pub(crate) fn h264_encoder() -> &'static str {
    static ENCODER: OnceLock<String> = OnceLock::new();
    ENCODER.get_or_init(|| {
        for encoder in ["h264_nvenc", "h264_qsv", "h264_amf", "h264_mf"] {
            #[cfg(test)]
            if encoder == "h264_nvenc" && crate::export::gpu::small_chip() {
                continue;
            }
            if probe_encoder(encoder, SMALL) {
                return encoder.to_string();
            }
        }
        "libx264".to_string()
    })
}

pub fn prewarm() {
    let encoder = h264_encoder();
    let runs = ffcmd("ffmpeg")
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let log = std::env::temp_dir().join("tcursor-ffmpeg.log");
    let full = std::fs::metadata(&log)
        .map(|m| m.len() > 64 * 1024)
        .unwrap_or(false);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(!full)
        .write(full)
        .truncate(full)
        .open(&log)
    {
        let _ = f.write_all(format!("encoder={encoder} ffmpeg_runs={runs:?}\n").as_bytes());
    }
}

fn capture_args(encoder: &str, (width, height): (u32, u32), fps: f64, vfr: bool) -> Vec<String> {
    let size = format!("{width}x{height}");
    let fr = format!("{fps:.4}");
    let rate: [&str; 2] = if vfr {
        ["-use_wallclock_as_timestamps", "1"]
    } else {
        ["-framerate", &fr]
    };
    let mode: &[&str] = if vfr {
        &["-fps_mode", "passthrough"]
    } else {
        &[]
    };
    let quality: &[&str] = match encoder {
        "libx264" => &["-preset", "veryfast", "-crf", "24"],
        "h264_nvenc" => &[
            "-preset", "p2", "-rc", "vbr", "-cq", "24", "-b:v", "12M", "-bf", "0",
        ],
        "h264_qsv" => &["-preset", "veryfast", "-b:v", "12M"],
        "h264_amf" => &["-quality", "speed", "-b:v", "12M"],
        _ => &["-b:v", "12M"],
    };
    let input = [
        "-y",
        "-f",
        "rawvideo",
        "-pixel_format",
        "bgra",
        "-video_size",
        &size,
    ];
    let output = ["-i", "pipe:0", "-c:v", encoder, "-pix_fmt", "yuv420p"];
    // Written in pieces of a second and turned into an ordinary file at the end, so a recording that
    // is cut off can still be read.
    let pieces = [
        "-movflags",
        "+hybrid_fragmented",
        "-frag_duration",
        "1000000",
    ];
    [&input[..], &rate, &output, &BT709, mode, quality, &pieces]
        .concat()
        .into_iter()
        .map(String::from)
        .collect()
}

impl FfmpegFrameSink {
    pub fn new(out_path: &str, width: u32, height: u32, fps: u32) -> std::io::Result<Self> {
        Self::spawn(out_path, width, height, fps as f64, false)
    }

    pub fn new_vfr(out_path: &str, width: u32, height: u32) -> std::io::Result<Self> {
        Self::spawn(out_path, width, height, 0.0, true)
    }

    fn spawn(
        out_path: &str,
        width: u32,
        height: u32,
        fps: f64,
        vfr: bool,
    ) -> std::io::Result<Self> {
        let args = capture_args(h264_encoder(), (width, height), fps, vfr);
        let child = ffcmd("ffmpeg")
            .args(&args)
            .arg(out_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        Ok(Self {
            child,
            width,
            height,
            warned: false,
        })
    }
}

impl FrameSink for FfmpegFrameSink {
    fn push(&mut self, f: &Frame) -> std::io::Result<bool> {
        let stdin = self.child.stdin.as_mut().expect("ffmpeg stdin");
        write_or_skip(stdin, f, (self.width, self.height), &mut self.warned)
    }
    fn finish(mut self: Box<Self>) -> std::io::Result<()> {
        drop(self.child.stdin.take());
        let status = self.child.wait()?;
        if !status.success() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("ffmpeg exited with {status}"),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "ffmpeg_encoder_tests.rs"]
mod tests;
