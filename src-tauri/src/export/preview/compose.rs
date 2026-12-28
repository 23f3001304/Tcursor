use crate::export::gpu::frame::Pixels;
use crate::export::pipeline::film_pipes::Held;
use crate::export::preview::film::Film;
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

fn latched_frame(
    map: &TimeMap,
    meta: &RenderMeta,
    film: &mut Film,
    pose: &FramePose,
) -> Option<Vec<u8>> {
    let m = pose.clip_mix?;
    let prev_ms = latched_ms(map, m.prev_out_ms, OUT_FPS)?;
    let mut prev = vec![0u8; meta.screen_bytes];
    if let Err(e) = film.screen(meta, prev_ms, &mut prev) {
        eprintln!("[PREVIEW] outgoing clip frame at {prev_ms}ms: {e}");
        return None;
    }
    Some(prev)
}

// What is still blending out at this moment: the span and the clip that were on screen before it.
pub(crate) fn from_before(
    r: &FrameRenderer,
    meta: &RenderMeta,
    film: &mut Film,
    pose: &FramePose,
) -> (Held, Held) {
    let span = pose.mix.and_then(|m| {
        let mut b = vec![0u8; meta.screen_bytes];
        let at = r.time_map().clip_of(m.hold_ms);
        film.screen(meta, at, &mut b)
            .ok()
            .map(|()| (m.prev_span, b))
    });
    let clip = pose.clip_mix.map(|m| m.prev_clip);
    let clip = clip.zip(latched_frame(r.time_map(), meta, film, pose));
    (span, clip)
}

// The picture a change-over leaves, unless the graphics card still has it from the last frame.
pub(crate) fn hold_left(
    r: &mut FrameRenderer,
    meta: &RenderMeta,
    film: &mut Film,
    pose: &FramePose,
) {
    let Some(cut) = pose.cut.as_ref().filter(|c| !r.holds(c)) else {
        return;
    };
    let mut screen = Vec::new();
    if cut.pose.as_ref().is_some_and(|p| p.empty) {
        screen = vec![0u8; meta.screen_bytes];
    }
    let at = cut.pose.as_ref().filter(|p| !p.empty);
    let at = at.and_then(|p| latched_ms(r.time_map(), p.out_t, OUT_FPS));
    if let Some(ms) = at {
        screen = vec![0u8; meta.screen_bytes];
        if let Err(e) = film.screen(meta, ms, &mut screen) {
            eprintln!("[PREVIEW] the picture before the change-over at {ms}ms: {e}");
        }
    }
    let shot = Shot::of(&screen);
    if let Err(e) = r.hold(cut, pose, shot) {
        eprintln!("[PREVIEW] change-over: {e}");
    }
}

pub(crate) fn composite_frame(
    renderer: &mut FrameRenderer,
    meta: &RenderMeta,
    paths: &ProjectPaths,
    at: PreviewAt,
) -> Result<Vec<u8>> {
    composite_from(renderer, meta, &mut Film::of(paths), at)
}

pub(super) fn composite_from(
    renderer: &mut FrameRenderer,
    meta: &RenderMeta,
    film: &mut Film,
    at: PreviewAt,
) -> Result<Vec<u8>> {
    renderer.reset_camera();
    let (out_ms, _) = at_instants(renderer.time_map(), at);
    let time_ms = shown_ms(renderer.time_map(), at);
    let pose = walk_to(renderer, meta.video_start, out_ms);

    let mut screen_buf = vec![0u8; meta.screen_bytes];
    let time_ms = match pose.empty {
        false => Some(time_ms),
        true => pose
            .leaves
            .and_then(|o| latched_ms(renderer.time_map(), o, OUT_FPS)),
    };
    if let Some(ms) = time_ms {
        film.screen(meta, ms, &mut screen_buf)?;
    }
    let (held, latched) = from_before(renderer, meta, film, &pose);
    let webcam = time_ms.and_then(|ms| film.webcam(meta, ms));
    hold_left(renderer, meta, film, &pose);
    let shot = Shot {
        screen: &screen_buf,
        held: held.as_ref().map(|(_, b)| b.as_slice()),
        latched: latched.as_ref().map(|(_, b)| b.as_slice()),
        webcam: webcam.as_deref(),
    };
    renderer.render_at(&pose, shot, Pixels::Bgra)?.into_vec()
}

#[cfg(test)]
#[path = "compose_tests.rs"]
mod tests;
