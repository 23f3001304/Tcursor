use super::{lf, lp, Panel, Scene};
use crate::export::camera::moves::{CamPose, CameraMoveTrack};
use crate::export::camera::{fit_durations, static_cam_pose};
use crate::export::types::{Camera, RectF, ZoomRegion};
use crate::settings::model::{CamZoomAction, ZoomSettings};

const FULL_ACTION_ROOM: f32 = 0.25;

fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn zoom_progress(scale: f32, target_scale: f32) -> f32 {
    ((scale - 1.0) / (target_scale - 1.0).max(0.001)).clamp(0.0, 1.0)
}

pub fn cam_action_at(
    regions: &[ZoomRegion],
    zoom: &ZoomSettings,
    out_t: u32,
) -> (CamZoomAction, f32) {
    let winner = regions
        .iter()
        .filter(|r| out_t >= r.start_ms && out_t <= r.end_ms)
        .max_by_key(|r| r.layer);
    let action = winner
        .and_then(|r| r.cam_action)
        .unwrap_or_else(|| zoom.resolved_cam_action());
    let target_scale = winner.map(|r| r.target_scale).unwrap_or(zoom.target_scale);
    (action, target_scale)
}

fn winner(regions: &[ZoomRegion], t: u32) -> Option<usize> {
    (0..regions.len())
        .filter(|&i| t >= regions[i].start_ms && t <= regions[i].end_ms)
        .max_by_key(|&i| (regions[i].layer, i))
}

fn taken_over(regions: &[ZoomRegion], t: u32) -> Option<(usize, f32)> {
    let now = winner(regions, t)?;
    let r = &regions[now];
    let since = (0..regions.len())
        .filter(|&i| (regions[i].layer, i) > (r.layer, now) && regions[i].end_ms < t)
        .map(|i| regions[i].end_ms + 1)
        .fold(r.start_ms, u32::max);
    let prev = winner(regions, since.checked_sub(1)?)?;
    let span = r.end_ms.saturating_sub(r.start_ms);
    let zoomed_by = r.start_ms + fit_durations(r.zoom_in_ms, r.zoom_out_ms, span).0;
    let dur = if since < zoomed_by {
        zoomed_by - since
    } else {
        r.zoom_in_ms
    };
    let p = (t - since) as f32 / dur.max(1) as f32;
    (p < 1.0).then(|| (prev, smoothstep(p)))
}

pub fn acted_camera(
    scene: &Scene,
    regions: &[ZoomRegion],
    zoom: &ZoomSettings,
    out_t: u32,
    scale: f32,
) -> Panel {
    let cam = scene.camera;
    let room = scene.screen.rect.w / cam.rect.w.max(0.001) - 1.0;
    let share = (room / FULL_ACTION_ROOM).clamp(0.0, 1.0);
    let (action, target) = cam_action_at(regions, zoom, out_t);
    let mut acted = apply_cam_zoom_action(cam, action, scale, target);
    if let Some((prev, f)) = taken_over(regions, out_t) {
        let r = &regions[prev];
        let action = r.cam_action.unwrap_or_else(|| zoom.resolved_cam_action());
        let from = apply_cam_zoom_action(cam, action, scale, r.target_scale);
        acted = lp(from, acted, f);
    }
    lp(cam, acted, share)
}

#[allow(clippy::too_many_arguments)]
pub fn posed_camera(
    scene: &Scene,
    moves: &CameraMoveTrack,
    regions: &[ZoomRegion],
    zoom: &ZoomSettings,
    out_t: u32,
    scale: f32,
    ow: f32,
    oh: f32,
) -> Panel {
    let acted = acted_camera(scene, regions, zoom, out_t, scale);
    let Some(p) = moves.sample(out_t, Some(static_cam_pose(&acted, ow, oh))) else {
        return acted;
    };
    let aspect = acted.rect.w / acted.rect.h.max(0.001);
    Panel {
        alpha: lf(acted.alpha, scene.camera.alpha, moves.hold(out_t)),
        ..override_camera(acted, p, ow, oh, aspect)
    }
}

pub fn shown_zoom(cam: Camera, screen_alpha: f32, ow: f32, oh: f32) -> Camera {
    let a = screen_alpha.clamp(0.0, 1.0);
    Camera {
        cx: lf(ow / 2.0, cam.cx, a),
        cy: lf(oh / 2.0, cam.cy, a),
        scale: lf(1.0, cam.scale, a),
    }
}

pub fn apply_cam_zoom_action(
    panel: Panel,
    action: CamZoomAction,
    scale: f32,
    target_scale: f32,
) -> Panel {
    match action {
        CamZoomAction::Shrink { to } => shrink_camera(panel, scale, target_scale, to),
        CamZoomAction::Hide => Panel {
            alpha: panel.alpha * (1.0 - smoothstep(zoom_progress(scale, target_scale))),
            ..panel
        },
        CamZoomAction::Stay => panel,
    }
}

pub fn shrink_camera(panel: Panel, scale: f32, target_scale: f32, min: f32) -> Panel {
    let z = zoom_progress(scale, target_scale);
    let m = 1.0 + (min.clamp(0.1, 1.0) - 1.0) * smoothstep(z);
    let (cx, cy) = (
        panel.rect.x + panel.rect.w / 2.0,
        panel.rect.y + panel.rect.h / 2.0,
    );
    let (w, h) = (panel.rect.w * m, panel.rect.h * m);
    Panel {
        rect: RectF {
            x: cx - w / 2.0,
            y: cy - h / 2.0,
            w,
            h,
        },
        radius: panel.radius * m,
        alpha: panel.alpha,
        ring_px: panel.ring_px * m,
        ring_color: panel.ring_color,
    }
}

pub fn rect_from_center(p: CamPose, ow: f32, oh: f32, aspect: f32) -> RectF {
    let h = p.size * oh;
    let w = h * aspect.max(0.01);
    RectF {
        x: p.x * ow - w / 2.0,
        y: p.y * oh - h / 2.0,
        w,
        h,
    }
}

pub fn override_camera(panel: Panel, p: CamPose, ow: f32, oh: f32, aspect: f32) -> Panel {
    let rect = rect_from_center(p, ow, oh, aspect);
    let m = rect.h / panel.rect.h.max(0.001);
    let radius = match p.round {
        Some(r) => r * rect.w.min(rect.h),
        None => panel.radius * m,
    };
    Panel {
        rect,
        radius,
        ring_px: panel.ring_px * m,
        ..panel
    }
}

#[cfg(test)]
#[path = "cam_jump_tests.rs"]
mod jump_tests;

#[cfg(test)]
#[path = "cam_tests.rs"]
mod cam_tests;

#[cfg(test)]
#[path = "action_tests.rs"]
mod action_tests;
