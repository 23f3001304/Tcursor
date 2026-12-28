use crate::export::gpu::frame::{Pixels, Rendered};
use crate::export::pipeline::film_pipes::{ClipDecode, Clock, Held, Pipes};
use crate::export::pipeline::plan_walk::{join_at, PlanCursor};
use crate::export::remap::ClipSpan;
use crate::export::render::{FramePose, FrameRenderer, Shot};
use anyhow::{anyhow, Result};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

#[derive(Debug)]
pub struct Cancelled;

impl std::fmt::Display for Cancelled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the export was cancelled")
    }
}

impl std::error::Error for Cancelled {}

// Where finished pictures go. `send` says no once nobody takes them any more.
pub trait Sink {
    fn send(&self, j: usize, frame: Rendered) -> bool;

    // A picture that would arrive too late is not drawn.
    fn wants(&self, _j: usize) -> bool {
        true
    }
}

#[derive(Default)]
pub struct Timing {
    pub dec: u128,
    pub comp: u128,
    pub send: u128,
}

// One run through the frames of a plan. `from` is the first one that is drawn; everything before it
// is only walked through, so that the camera and the pointer arrive as they would have.
pub struct Job<'a> {
    pub plan: &'a [u64],
    pub spans: &'a [ClipSpan],
    pub dec: ClipDecode,
    pub clock: Clock,
    pub want: Pixels,
    pub from: usize,
    pub stop: &'a AtomicBool,
}

impl Job<'_> {
    fn base(&self) -> u64 {
        let own = self.spans.iter().rfind(|s| s.plan_start <= self.from);
        match self.from {
            0 => 0,
            _ if own.is_some_and(|s| s.scene) => 0,
            j => self.clock.run_up(self.plan[j]),
        }
    }

    pub fn seek_ms(&self) -> Option<u64> {
        let base = self.base();
        (base > 0).then(|| base * 1000 / self.clock.out_fps)
    }
}

// `prime` is asked once, at the first frame, for the pictures that were on screen before it.
pub fn run(
    r: &mut FrameRenderer,
    pipes: &mut Pipes,
    job: &Job,
    prime: impl FnOnce(&mut FrameRenderer, &FramePose) -> (Held, Held),
    sink: &impl Sink,
    mut done: impl FnMut(usize),
) -> Result<(u64, Timing)> {
    let mut timing = Timing::default();
    let mut cursor = PlanCursor::starting(job.plan.to_vec(), job.from, job.base());
    let (mut prime, mut sent, mut failed) = (Some(prime), 0u64, None);
    r.walk_plan(
        job.clock.video_start,
        job.clock.out_fps,
        job.plan,
        job.plan.len(),
        1000.0 / job.clock.out_fps as f32,
        |r, j, _k, pose| {
            if job.stop.load(Ordering::Relaxed) {
                failed = Some(Cancelled.into());
                return false;
            }
            if j < job.from {
                return true;
            }
            if let Some(prime) = prime.take().filter(|_| j > 0) {
                (pipes.held, pipes.clip_held) = prime(r, pose);
            }
            match frame(r, pipes, job, &mut cursor, sink, (j, pose), &mut timing) {
                Ok(Went::Drawn) => sent += 1,
                Ok(Went::Skipped) => {}
                Ok(Went::Refused) => return false,
                Err(e) => {
                    failed = Some(e);
                    return false;
                }
            }
            done(j);
            true
        },
    );
    match failed {
        Some(e) => Err(e),
        None => Ok((sent, timing)),
    }
}

enum Went {
    Drawn,
    Skipped,
    Refused,
}

fn frame(
    r: &mut FrameRenderer,
    pipes: &mut Pipes,
    job: &Job,
    cursor: &mut PlanCursor,
    sink: &impl Sink,
    (j, pose): (usize, &FramePose),
    timing: &mut Timing,
) -> Result<Went> {
    // Before anything is decoded: what is held now is the last picture before this frame.
    let blank = || vec![0u8; job.dec.screen_bytes];
    if let Some(cut) = pose.cut.as_ref().filter(|c| !r.holds(c)) {
        let none = pipes.spipe.held().is_none().then(blank);
        let screen = pipes.spipe.held().or(none.as_deref());
        r.hold(cut, pose, Shot::of(screen.unwrap_or(&[])))?;
    }
    let joins = j > job.from && !pose.empty;
    if let Some(join) = join_at(job.spans, job.plan, j).filter(|_| joins) {
        pipes.latch_clip(join.prev_clip);
        if join.respawn {
            cursor.rebase(pipes.rewind(&job.dec, &job.clock, join.first_k)?);
        }
    }
    let d0 = Instant::now();
    if pose.empty {
        cursor.pass();
    } else {
        let step = cursor
            .next()
            .expect("the plan cursor and the walk cover the same frames");
        for _ in 0..step.decodes_needed {
            pipes.advance(&job.dec.video)?;
        }
    }
    pipes.feed_bg(r);
    timing.dec += d0.elapsed().as_micros();
    let c0 = Instant::now();
    let none = (pose.empty && pipes.spipe.held().is_none()).then(blank);
    let Some(screen) = pipes.spipe.held().or(none.as_deref()) else {
        return Err(anyhow!("no screen frame held at output frame {j}"));
    };
    let to_hold = pose.hold.map(|i| (i, screen.to_vec()));
    let drawn = match sink.wants(j) {
        false => None,
        true => {
            let latched = match (pose.clip_mix, pipes.clip_held.as_ref()) {
                (Some(m), Some((c, prev))) if *c == m.prev_clip => Some(prev.as_slice()),
                _ => None,
            };
            let mix = pose.mix.as_ref();
            let held = mix
                .and_then(|m| pipes.held.as_ref().filter(|(i, _)| *i == m.prev_span))
                .map(|(_, b)| b.as_slice());
            let shot = Shot {
                screen,
                held,
                latched,
                webcam: pipes.last_webcam.as_deref(),
            };
            Some(r.render_at(pose, shot, job.want)?)
        }
    };
    if let Some(h) = to_hold {
        pipes.held = Some(h);
    }
    timing.comp += c0.elapsed().as_micros();
    let Some(picture) = drawn else {
        return Ok(Went::Skipped);
    };
    let s0 = Instant::now();
    let ok = sink.send(j, picture);
    timing.send += s0.elapsed().as_micros();
    Ok(if ok { Went::Drawn } else { Went::Refused })
}
