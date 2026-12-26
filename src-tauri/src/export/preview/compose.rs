use crate::export::gpu::frame::Pixels;
use crate::export::pipeline::ffio::{probe_duration, RawDecoder};
use crate::export::remap::TimeMap;
use crate::export::render::{FramePose, FrameRenderer, RenderMeta, Shot, OUT_FPS, OUT_STEP_MS};
use crate::session::paths::ProjectPaths;
use anyhow::Result;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewAt {
    Clip(u32),
    Out(u32),
}

pub fn at_instants(map: &TimeMap, at: PreviewAt) -> (u32, u32) {
    match at {
        PreviewAt::Clip(t) => (map.out_of(t), t),
        PreviewAt::Out(o) => (o, map.clip_of(o)),
    }
}

fn latched_ms(map: &TimeMap, prev_out_ms: u32, fps: u64) -> Option<u32> {
    let plan = map.frame_plan(fps);
    let last = (plan.len() as u64).checked_sub(1)?;
    let j = (prev_out_ms as u64 * fps / 1000).min(last) as usize;
    Some((plan[j] * 1000 / fps) as u32)
}

fn shown_ms(map: &TimeMap, at: PreviewAt) -> u32 {
    let (_, time_ms) = at_instants(map, at);
    match at {
        PreviewAt::Clip(_) => time_ms,
        PreviewAt::Out(o) => latched_ms(map, o, OUT_FPS).unwrap_or(time_ms),
    }
}

pub(crate) fn walk_to(r: &mut FrameRenderer, video_start: u64, out_ms: u32) -> FramePose {
    let map = r.time_map().clone();
    let plan = map.frame_plan(OUT_FPS);
    if plan.is_empty() {
        return r.step_camera(video_start, 0, OUT_STEP_MS);
    }
    let j_target = (out_ms as u64 * OUT_FPS / 1000).min(plan.len() as u64 - 1) as usize;
    r.walk_plan(
        video_start,
        OUT_FPS,
        &plan,
        j_target,
        OUT_STEP_MS,
        |_, _, _, _| true,
    )
    .expect("plan is non-empty")
}

const LOOK_BACK_MS: [u64; 2] = [200, 2_000];

fn frame_or_last(
    film: &std::path::Path,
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

fn decode_screen(
    paths: &ProjectPaths,
    meta: &RenderMeta,
    time_ms: u32,
    buf: &mut [u8],
) -> Result<()> {
    let open = |ms: u64| {
        RawDecoder::spawn(
            &paths.video(),
            0.0,
            false,
            Some(ms),
            meta.screen_crop,
            None,
            None,
            "nv12",
            meta.screen_bytes,
        )
    };
    if !frame_or_last(&paths.video(), time_ms as u64, buf, open)? {
        anyhow::bail!("no screen frame at {time_ms}ms or before it");
    }
    Ok(())
}

fn decode_webcam(paths: &ProjectPaths, meta: &RenderMeta, time_ms: u32) -> Option<Vec<u8>> {
    if !paths.webcam().exists() {
        return None;
    }
    let dims = (meta.webcam_w, meta.webcam_h);
    let bytes = Pixels::Nv12.bytes(dims.0, dims.1);
    let mut buf = vec![0u8; bytes];
    let open = |ms: u64| {
        RawDecoder::spawn(
            &paths.webcam(),
            OUT_FPS as f64,
            false,
            Some(ms),
            None,
            Some(dims),
            None,
            "nv12",
            bytes,
        )
    };
    let at_ms = meta.video_start + time_ms as u64;
    match frame_or_last(&paths.webcam(), at_ms, &mut buf, open) {
        Ok(true) => Some(buf),
        Ok(false) => None,
        Err(e) => {
            eprintln!("[PREVIEW] webcam frame at {time_ms}ms: {e}");
            None
        }
    }
}

fn latched_frame(
    map: &TimeMap,
    meta: &RenderMeta,
    paths: &ProjectPaths,
    pose: &FramePose,
) -> Option<Vec<u8>> {
    let m = pose.clip_mix?;
    let prev_ms = latched_ms(map, m.prev_out_ms, OUT_FPS)?;
    let mut prev = vec![0u8; meta.screen_bytes];
    if let Err(e) = decode_screen(paths, meta, prev_ms, &mut prev) {
        eprintln!("[PREVIEW] outgoing clip frame at {prev_ms}ms: {e}");
        return None;
    }
    Some(prev)
}

pub(super) fn composite_frame(
    renderer: &mut FrameRenderer,
    meta: &RenderMeta,
    paths: &ProjectPaths,
    at: PreviewAt,
) -> Result<Vec<u8>> {
    renderer.reset_camera();
    let (out_ms, _) = at_instants(renderer.time_map(), at);
    let time_ms = shown_ms(renderer.time_map(), at);
    let pose = walk_to(renderer, meta.video_start, out_ms);

    let mut screen_buf = vec![0u8; meta.screen_bytes];
    decode_screen(paths, meta, time_ms, &mut screen_buf)?;
    let latched = latched_frame(renderer.time_map(), meta, paths, &pose);

    let prev = pose.mix.and_then(|m| {
        let clip = renderer.time_map().clip_of(m.hold_ms);
        let mut b = vec![0u8; meta.screen_bytes];
        decode_screen(paths, meta, clip, &mut b).ok().map(|()| b)
    });

    let webcam = decode_webcam(paths, meta, time_ms);
    let shot = Shot {
        screen: &screen_buf,
        held: prev.as_deref(),
        latched: latched.as_deref(),
        webcam: webcam.as_deref(),
    };
    renderer.render_at(&pose, shot, Pixels::Bgra)?.into_vec()
}

#[cfg(test)]
#[path = "compose_tests.rs"]
mod tests;
