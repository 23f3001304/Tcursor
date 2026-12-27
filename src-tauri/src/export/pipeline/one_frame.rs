use crate::export::pipeline::ffio::{probe_duration, RawDecoder};
use crate::export::render::OUT_FPS;
use anyhow::Result;
use std::path::Path;

const LOOK_BACK_MS: [u64; 2] = [200, 2_000];

pub fn frame_or_last(
    film: &Path,
    at_ms: u64,
    buf: &mut [u8],
    open: impl Fn(u64) -> Result<RawDecoder>,
) -> Result<bool> {
    if open(at_ms)?.read_frame(buf)? {
        return Ok(true);
    }
    let end = match (probe_duration(film)? * 1000.0) as u64 {
        0 => at_ms,
        end => end.min(at_ms),
    };
    for back in LOOK_BACK_MS {
        let (mut dec, mut found) = (open(end.saturating_sub(back))?, false);
        while dec.read_frame(buf)? {
            found = true;
        }
        if found {
            return Ok(true);
        }
    }
    Ok(false)
}

// How long before the wanted moment decoding starts. A seek begins with the first picture after it, so
// it has to begin where an older one is sure to come up.
const RUN_UP_MS: u64 = 500;

// The picture of the recording at `time_ms`, as nv12. It is found on the export's own grid of
// pictures, so both show the same one also where two pictures of the recording meet.
pub fn screen_at(
    video: &Path,
    crop: Option<(u32, u32)>,
    time_ms: u32,
    buf: &mut [u8],
) -> Result<()> {
    let bytes = buf.len();
    let open = |rate: f64, ms: Option<u64>| {
        RawDecoder::spawn(video, rate, false, ms, crop, None, None, "nv12", bytes)
    };
    let k = (time_ms as u64 * OUT_FPS).div_ceil(1000);
    let from = k.saturating_sub(RUN_UP_MS * OUT_FPS / 1000);
    let mut dec = open(OUT_FPS as f64, (from > 0).then(|| from * 1000 / OUT_FPS))?;
    let mut found = false;
    for _ in from..=k {
        if !dec.read_frame(buf)? {
            break;
        }
        found = true;
    }
    if !found && !frame_or_last(video, time_ms as u64, buf, |ms| open(0.0, Some(ms)))? {
        anyhow::bail!("no screen frame at {time_ms}ms or before it");
    }
    Ok(())
}
