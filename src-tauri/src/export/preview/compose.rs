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

// Walks to a moment as the export does. Also gives back how the frames numbered `also` looked on the way, with their
// places in the recording.
pub(crate) fn walk_to(
    r: &mut FrameRenderer,
    video_start: u64,
    out_ms: u32,
    also: &[usize],
) -> (FramePose, Vec<(u32, FramePose)>) {
    let map = r.time_map().clone();
    let plan = map.frame_plan(OUT_FPS);
    if plan.is_empty() {
        return (r.step_camera(video_start, 0, OUT_STEP_MS), Vec::new());
    }
    let j_target = (out_ms as u64 * OUT_FPS / 1000).min(plan.len() as u64 - 1) as usize;
    let mut there = Vec::new();
    let last = r.walk_plan(
        video_start,
        OUT_FPS,
        &plan,
        j_target,
        OUT_STEP_MS,
        |_, j, k, pose| {
            if also.binary_search(&j).is_ok() {
                there.push(((k * 1000 / OUT_FPS) as u32, pose.clone()));
            }
            true
        },
    );
    (last.expect("plan is non-empty"), there)
}

// Goes to a moment and draws the pictures that effects look back at from there, as the export has done on its way.
// It costs one decode of that stretch and up to a dozen pictures, and nothing when no effect looks back.
pub(crate) fn arrive(
    r: &mut FrameRenderer,
    meta: &RenderMeta,
    film: &mut Film,
    out_ms: u32,
) -> FramePose {
    r.reset_camera();
    r.forget_pasts();
    let also = r.looks_back_at(out_ms);
    let (pose, there) = walk_to(r, meta.video_start, out_ms, &also);
    let times: Vec<u32> = there.iter().map(|t| t.0).collect();
    match film.screens(meta, &times) {
        Err(e) => eprintln!("[PREVIEW] the pictures before {out_ms}ms: {e}"),
        Ok(all) => {
            for ((_, pose), screen) in there.iter().zip(&all) {
                hold_left(r, meta, film, pose);
                if let Err(e) = r.glance(pose, Shot::of(screen)) {
                    eprintln!("[PREVIEW] a picture before {out_ms}ms: {e}");
                }
            }
        }
    }
    pose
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
    let (out_ms, _) = at_instants(renderer.time_map(), at);
    let time_ms = shown_ms(renderer.time_map(), at);
    let pose = arrive(renderer, meta, film, out_ms);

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
