use super::ease;
use super::glide::glide;
use crate::export::types::{Camera, Easing};

fn h10(u: f32) -> f32 {
    u * (u - 1.0) * (u - 1.0)
}

pub(crate) struct Transition {
    from: Camera,
    vel: (f32, f32, f32),
    t: f32,
    dur: f32,
    easing: Easing,
}

impl Transition {
    pub(crate) fn open(
        from: Camera,
        vel: (f32, f32, f32),
        dt_ms: f32,
        dur_ms: f32,
        easing: Easing,
    ) -> Self {
        Self {
            from,
            vel,
            t: 0.0,
            dur: (dur_ms + dt_ms).max(1.0),
            easing,
        }
    }

    pub(crate) fn blend(&mut self, dt_ms: f32, target: Camera, frame_w: f32) -> Option<Camera> {
        self.t += dt_ms;
        if self.t >= self.dur {
            return None;
        }
        let u = self.t / self.dur;
        let (e, h) = (ease(self.easing, u), h10(u) * self.dur);
        let c = glide(self.from, target, e, frame_w);
        Some(Camera {
            cx: c.cx + h * self.vel.0,
            cy: c.cy + h * self.vel.1,
            scale: c.scale + h * self.vel.2,
        })
    }
}

#[cfg(test)]
#[path = "handoff_tests.rs"]
mod tests;
