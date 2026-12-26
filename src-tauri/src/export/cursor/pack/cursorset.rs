use crate::events::model::{EventKind, MouseEvent};
use crate::events::track::cursortype::{CursorTrack, CursorType};
use crate::export::cursor::draw::busy::{busy_pose, BusyPose, BusySpec};
use crate::export::cursor::draw::cursordraw::{bounce_scale, cursor_px, draw_cursor, Look};
use crate::export::cursor::draw::cursormorph::{draw_glass, GlassPose};
use crate::export::cursor::draw::sprite::{decode_sprite, CursorSprite};
use crate::export::cursor::draw::stamp::{Canvas, Clip};
use crate::export::cursor::draw::trail::Trail;
use crate::export::scene::Panel;
use crate::export::types::{Camera, FramePoint, RectF};
use crate::settings::cursor::{CursorSettings, CursorStyle};
use rayon::prelude::*;
use std::collections::HashMap;

pub(crate) const SPRITES: &[(CursorType, &[u8], (f32, f32))] = &[
    (
        CursorType::Arrow,
        include_bytes!("../../../../assets/cursors/pointer.png"),
        (0.155, 0.045),
    ),
    (
        CursorType::Hand,
        include_bytes!("../../../../assets/cursors/hand.png"),
        (0.49, 0.22),
    ),
    (
        CursorType::IBeam,
        include_bytes!("../../../../assets/cursors/ibeam.png"),
        (0.50, 0.50),
    ),
    (
        CursorType::ResizeNs,
        include_bytes!("../../../../assets/cursors/resize_ns.png"),
        (0.50, 0.50),
    ),
    (
        CursorType::ResizeEw,
        include_bytes!("../../../../assets/cursors/resize_ew.png"),
        (0.50, 0.50),
    ),
    (
        CursorType::ResizeNwse,
        include_bytes!("../../../../assets/cursors/resize_nwse.png"),
        (0.50, 0.50),
    ),
    (
        CursorType::ResizeNesw,
        include_bytes!("../../../../assets/cursors/resize_nesw.png"),
        (0.50, 0.50),
    ),
    (
        CursorType::Move,
        include_bytes!("../../../../assets/cursors/move.png"),
        (0.50, 0.50),
    ),
    (
        CursorType::Busy,
        include_bytes!("../../../../assets/cursors/busy.png"),
        (0.50, 0.50),
    ),
];

pub struct CursorPrep {
    pub set: HashMap<CursorType, CursorSprite>,
    pub track: CursorTrack,
    pub click_ms: Vec<u32>,
    pub recent: Trail,
    pub busy: Option<BusySpec>,
    pub busy_frames: Vec<CursorSprite>,
    pub glass: bool,
    pub masks: HashMap<CursorType, std::sync::Arc<crate::export::fx::fx_lens::LensMask>>,
    pub drags: Vec<crate::export::fx::fx_lens::DragSpan>,
}

pub fn draws_synthetic(cursor: &CursorSettings, os_cursor_in_video: bool) -> bool {
    cursor.style == CursorStyle::Enhanced || cursor.plain_os(os_cursor_in_video)
}

pub fn prep(
    cursor: &CursorSettings,
    events: &[MouseEvent],
    track: CursorTrack,
    dark: bool,
    os_cursor_in_video: bool,
) -> Option<CursorPrep> {
    if !draws_synthetic(cursor, os_cursor_in_video) {
        return None;
    }
    let dark = dark && crate::export::cursor::pack::theme_inverts(&cursor.pack);
    let load = |png: &[u8], hot| {
        let mut spr = decode_sprite(png, hot)?;
        if dark {
            spr.invert();
        }
        Some(spr)
    };
    let set: HashMap<CursorType, CursorSprite> =
        crate::export::cursor::pack::sprite_sources(&cursor.pack)
            .into_par_iter()
            .filter_map(|(ty, png, hot)| Some((ty, load(&png, hot)?)))
            .collect();
    set.get(&CursorType::Arrow)?;
    let click_ms = events
        .iter()
        .filter(|e| e.kind == EventKind::Down)
        .map(|e| e.t)
        .collect();
    let busy_frames = crate::export::cursor::pack::busy_frames(&cursor.pack)
        .par_iter()
        .filter_map(|png| load(png, (0.5, 0.5)))
        .collect();
    let busy = crate::export::cursor::pack::busy_spec(&cursor.pack);
    let glass = crate::export::cursor::pack::is_glass(&cursor.pack);
    let masks = if glass {
        set.iter()
            .map(|(k, s)| {
                (
                    *k,
                    std::sync::Arc::new(crate::export::fx::fx_lens::mask_of(&cursor.pack, *k, s)),
                )
            })
            .collect()
    } else {
        HashMap::new()
    };
    let drags = crate::export::fx::fx_lens::drag_spans(events);
    Some(CursorPrep {
        set,
        track,
        click_ms,
        recent: Trail::default(),
        busy,
        busy_frames,
        glass,
        masks,
        drags,
    })
}

fn posed<'a>(
    set: &'a HashMap<CursorType, CursorSprite>,
    track: &CursorTrack,
    busy: Option<BusySpec>,
    frames: &'a [CursorSprite],
    ev_t: u32,
    out_t: u32,
) -> (Option<&'a CursorSprite>, BusyPose) {
    let spr = sprite_for(set, track, ev_t);
    if track.type_at(ev_t) != CursorType::Busy {
        return (spr, BusyPose::still());
    }
    let Some(spec) = busy else {
        return (spr, BusyPose::still());
    };
    let pose = busy_pose(&spec, out_t);
    match frames.get(pose.frame as usize) {
        Some(frame) => (Some(frame), BusyPose::still()),
        None => (spr, pose),
    }
}

pub fn sprite_for<'a>(
    set: &'a HashMap<CursorType, CursorSprite>,
    track: &CursorTrack,
    ev_t: u32,
) -> Option<&'a CursorSprite> {
    let t = track.type_at(ev_t);
    set.get(&t).or_else(|| set.get(&CursorType::Arrow))
}

pub struct Shown<'a> {
    pub cur: FramePoint,
    pub cam: Camera,
    pub screen: &'a Panel,
    pub inset_w: f32,
    pub ev_t: u32,
    pub out_t: u32,
    pub tilt_deg: f32,
}

pub fn draw(cp: &mut CursorPrep, out: &mut Canvas, s: Shown, c: &CursorSettings, plain_os: bool) {
    let place = frame_placement(s.cur, s.cam, out.w, out.h, s.screen, s.inset_w);
    let Some(Place {
        pos,
        panel,
        clip,
        alpha,
    }) = place
    else {
        return;
    };
    let tilt = if plain_os { 0.0 } else { s.tilt_deg };
    if cp.glass && !plain_os {
        let (prev, kind, morph, angle) =
            crate::export::fx::fx_lensbuild::morph_at(cp, s.ev_t, s.out_t);
        let g = GlassPose {
            prev,
            kind,
            morph,
            angle_deg: angle + tilt,
            panel,
            alpha: crate::export::fx::fx_lens::SPRITE_ALPHA * alpha,
        };
        draw_glass(cp, out, pos, g, clip, (s.ev_t, s.out_t), c);
        return;
    }
    cp.recent.reach(s.out_t, pos);
    let (spr, mut pose) = if plain_os {
        (cp.set.get(&CursorType::Arrow), BusyPose::still())
    } else {
        posed(
            &cp.set,
            &cp.track,
            cp.busy,
            &cp.busy_frames,
            s.ev_t,
            s.out_t,
        )
    };
    pose.angle_deg += tilt;
    let Some(spr) = spr else {
        return;
    };
    let bounce = c.click_bounce && !plain_os;
    let look = Look {
        size_px: cursor_px(c.size, out.h, panel),
        blur: if plain_os { 0.0 } else { c.motion_blur },
        bounce: bounce_scale(&cp.click_ms, s.ev_t, bounce, c.bounce_intensity),
        pose,
        alpha,
    };
    draw_cursor(out, spr, &cp.recent, &look, clip);
}

pub struct Place {
    pub pos: (f32, f32),
    pub panel: f32,
    pub clip: Clip,
    pub alpha: f32,
}

pub fn frame_placement(
    cur: FramePoint,
    cam: Camera,
    ow: u32,
    oh: u32,
    screen: &Panel,
    inset_w: f32,
) -> Option<Place> {
    if screen.alpha <= 0.01 {
        return None;
    }
    let pos = crate::export::coordmap::project(cur.x, cur.y, cam, ow, oh);
    let panel = (screen.rect.w / inset_w.max(1.0)).clamp(0.1, 1.0);
    Some(Place {
        pos,
        panel,
        clip: project_rect(screen.rect, cam, ow, oh),
        alpha: screen.alpha.min(1.0),
    })
}

fn project_rect(r: RectF, cam: Camera, ow: u32, oh: u32) -> (i32, i32, i32, i32) {
    let (x0, y0) = crate::export::coordmap::project(r.x, r.y, cam, ow, oh);
    let (x1, y1) = crate::export::coordmap::project(r.x + r.w, r.y + r.h, cam, ow, oh);
    (
        x0.max(0.0) as i32,
        y0.max(0.0) as i32,
        x1.min(ow as f32) as i32,
        y1.min(oh as f32) as i32,
    )
}

#[cfg(test)]
#[path = "cursorset_tests.rs"]
mod tests;
