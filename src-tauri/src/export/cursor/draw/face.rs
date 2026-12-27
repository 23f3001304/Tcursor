use crate::events::track::cursortype::CursorType;
use crate::export::cursor::draw::busy::{busy_pose, BusyPose};
use crate::export::cursor::draw::sprite::CursorSprite;
use crate::export::cursor::pack::cursorset::CursorPrep;

pub struct Face<'a> {
    pub spr: &'a CursorSprite,
    pub pose: BusyPose,
}

pub fn face(cp: &CursorPrep, kind: CursorType, out_t: u32) -> Option<Face<'_>> {
    let spr = cp
        .set
        .get(&kind)
        .or_else(|| cp.set.get(&CursorType::Arrow))?;
    let pose = match cp.busy.filter(|_| kind == CursorType::Busy) {
        Some(spec) => busy_pose(&spec, out_t),
        None => {
            return Some(Face {
                spr,
                pose: BusyPose::still(),
            })
        }
    };
    Some(match cp.busy_frames.get(pose.frame as usize) {
        Some(spr) => Face {
            spr,
            pose: BusyPose::still(),
        },
        None => Face { spr, pose },
    })
}

const GROW_FROM: f32 = 0.7;

pub struct Share {
    pub kind: CursorType,
    pub alpha: f32,
    pub scale: f32,
}

pub fn shares((kind, prev, m): (CursorType, CursorType, f32)) -> Vec<Share> {
    let of = |kind, s: f32| Share {
        kind,
        alpha: s,
        scale: GROW_FROM + (1.0 - GROW_FROM) * s,
    };
    if m >= 1.0 || prev == kind {
        return vec![of(kind, 1.0)];
    }
    let m = m.max(0.0);
    vec![of(prev, 1.0 - m), of(kind, m)]
}

#[cfg(test)]
#[path = "face_tests.rs"]
mod tests;
