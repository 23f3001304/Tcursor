use crate::events::model::{EventKind, MouseEvent};
use crate::events::track::cursortype::{CursorTrack, CursorType};
use crate::export::cursor::draw::busy::BusySpec;
use crate::export::cursor::draw::cursordraw::{bounce_scale, cursor_px, draw_cursor, Look};
use crate::export::cursor::draw::cursormorph::{draw_glass, GlassPose};
use crate::export::cursor::draw::face::{face, shares, Face};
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
        (0.1648, 0.1153),
    ),
    (
        CursorType::Hand,
        include_bytes!("../../../../assets/cursors/hand.png"),
        (0.3984, 0.0393),
    ),
    (
        CursorType::IBeam,
        include_bytes!("../../../../assets/cursors/ibeam.png"),
        (0.5, 0.4844),
    ),
    (
        CursorType::ResizeNs,
        include_bytes!("../../../../assets/cursors/resize_ns.png"),
        (0.5, 0.4844),
    ),
    (
        CursorType::ResizeEw,
        include_bytes!("../../../../assets/cursors/resize_ew.png"),
        (0.5, 0.4844),
    ),
    (
        CursorType::ResizeNwse,
        include_bytes!("../../../../assets/cursors/resize_nwse.png"),
        (0.5, 0.4844),
    ),
    (
        CursorType::ResizeNesw,
        include_bytes!("../../../../assets/cursors/resize_nesw.png"),
        (0.5, 0.4844),
    ),
    (
        CursorType::Move,
        include_bytes!("../../../../assets/cursors/move.png"),
        (0.5, 0.4844),
    ),
    (
        CursorType::Busy,
        include_bytes!("../../../../assets/cursors/busy.png"),
        (0.5, 0.4844),
    ),
];

pub struct CursorPrep {
    pub set: HashMap<CursorType, CursorSprite>,
    pub track: CursorTrack,
    pub click_ms: Vec<u32>,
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
    let waits = track.samples.iter().any(|s| s.1 == CursorType::Busy);
    let busy_frames = waits
        .then(|| crate::export::cursor::pack::busy_frames(&cursor.pack))
        .unwrap_or_default()
        .par_iter()
        .filter_map(|(png, hot)| load(png, *hot))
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
        busy,
        busy_frames,
        glass,
        masks,
        drags,
    })
}

pub struct Shown<'a> {
    pub cur: FramePoint,
    pub cam: Camera,
    pub screen: &'a Panel,
    pub inset_w: f32,
    pub ev_t: u32,
    pub out_t: u32,
    pub tilt_deg: f32,
    pub trail: &'a Trail,
}

pub fn draw(cp: &CursorPrep, out: &mut Canvas, s: Shown, c: &CursorSettings, plain_os: bool) {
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
            trail: s.trail,
            out_t: s.out_t,
        };
        draw_glass(cp, out, pos, g, clip, s.ev_t, c);
        return;
    }
    let now = match plain_os {
        true => (CursorType::Arrow, CursorType::Arrow, 1.0),
        false => crate::export::fx::fx_lens::kind_morph(&cp.track, s.ev_t),
    };
    let bounce = bounce_scale(
        &cp.click_ms,
        s.ev_t,
        c.click_bounce && !plain_os,
        c.bounce_intensity,
    );
    for share in shares(now) {
        let Some(Face { spr, mut pose }) = face(cp, share.kind, s.out_t) else {
            continue;
        };
        pose.angle_deg += tilt;
        let look = Look {
            size_px: cursor_px(c.size, out.h, panel),
            blur: if plain_os { 0.0 } else { c.motion_blur },
            bounce: bounce * share.scale,
            pose,
            alpha: alpha * share.alpha,
        };
        draw_cursor(out, spr, s.trail, &look, clip);
    }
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
