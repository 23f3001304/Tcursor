use crate::export::gpu::frame::Pixels;
use crate::export::settings::Format;

// INVARIANT: a palette per picture. One for the whole video holds every picture in memory until the
// last one, about a quarter of a gigabyte a second at 1080p.
const GIF_COLOURS: &str = "[0:v] split [a][b];[a] palettegen=stats_mode=single [p];\
    [b][p] paletteuse=new=1:dither=bayer:bayer_scale=4";

const BT709: [&str; 8] = [
    "-colorspace",
    "bt709",
    "-color_primaries",
    "bt709",
    "-color_trc",
    "bt709",
    "-color_range",
    "tv",
];

fn ss(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

// Bits a second for the encoders that take no quality number: 12M at 1080p60 and quality 24, growing
// with the picture, the frame rate and the quality (six steps double it).
pub fn bitrate((w, h): (u32, u32), fps: u64, crf: u8) -> u64 {
    let pixels = w as f64 * h as f64 * fps.max(1) as f64;
    let size = (pixels / (1920.0 * 1080.0 * 60.0)).powf(0.8);
    let quality = 2f64.powf((24.0 - crf as f64) / 6.0);
    ((12e6 * size * quality) as u64).clamp(1_000_000, 240_000_000)
}

pub(crate) fn h264_args(encoder: &str, size: (u32, u32), fps: u64, crf: u8) -> Vec<String> {
    let crf_s = crf.to_string();
    let rate = bitrate(size, fps, crf);
    let (rate_s, most, room) = (
        rate.to_string(),
        (rate * 3 / 2).to_string(),
        (rate * 2).to_string(),
    );
    let capped = ["-b:v", &rate_s, "-maxrate", &most, "-bufsize", &room];
    match encoder {
        "libx264" => ss(&["-preset", "veryfast", "-crf", &crf_s]),
        "h264_nvenc" => ss(&[
            "-preset",
            "p4",
            "-tune",
            "hq",
            "-rc",
            "vbr",
            "-cq",
            &crf_s,
            "-b:v",
            "0",
            "-spatial-aq",
            "1",
            "-temporal-aq",
            "1",
            "-rc-lookahead",
            "16",
            "-bf",
            "2",
        ]),
        "h264_qsv" => [ss(&["-preset", "medium"]), ss(&capped)].concat(),
        "h264_amf" => [ss(&["-quality", "quality"]), ss(&capped)].concat(),
        _ => ss(&capped),
    }
}

pub fn export_args(
    format: Format,
    h264_encoder: &str,
    (width, height): (u32, u32),
    fps: u64,
    crf: u8,
    pixels: Pixels,
    out_path: &str,
) -> Vec<String> {
    let size = format!("{width}x{height}");
    let (fr, crf_s, gop) = (fps.to_string(), crf.to_string(), (fps * 2).to_string());
    let (layout, colours): (&str, &[&str]) = match pixels {
        Pixels::Nv12 => ("nv12", &BT709),
        Pixels::Bgra => ("bgra", &[]),
    };
    let mut a = ss(&["-y", "-v", "error", "-f", "rawvideo"]);
    a.extend(ss(&["-pixel_format", layout, "-video_size", &size]));
    a.extend(ss(&["-framerate", &fr]));
    a.extend(ss(colours));
    a.extend(ss(&["-i", "pipe:0"]));
    match format {
        Format::Mp4 => {
            let pix = if h264_encoder == "libx264" {
                "yuv420p"
            } else {
                "nv12"
            };
            a.extend(ss(&["-c:v", h264_encoder, "-pix_fmt", pix, "-g", &gop]));
            a.extend(h264_args(h264_encoder, (width, height), fps, crf));
            a.extend(ss(colours));
        }
        Format::WebM => {
            a.extend(ss(&["-c:v", "libvpx-vp9", "-pix_fmt", "yuv420p"]));
            a.extend(ss(&["-crf", &crf_s, "-b:v", "0", "-g", &gop]));
            a.extend(ss(&["-deadline", "good", "-cpu-used", "4"]));
            a.extend(ss(&["-row-mt", "1", "-tile-columns", "2"]));
            a.extend(ss(colours));
        }
        Format::Gif => {
            a.extend(ss(&["-filter_complex", GIF_COLOURS, "-loop", "0"]));
        }
    }
    a.push(out_path.to_string());
    a
}

#[cfg(test)]
#[path = "ffmpeg_args_tests.rs"]
mod tests;
