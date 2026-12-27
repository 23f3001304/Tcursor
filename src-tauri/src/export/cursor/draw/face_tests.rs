use super::*;
use crate::events::track::cursortype::CursorTrack;
use crate::export::cursor::draw::busy::{BusyAnim, BusySpec};
use std::collections::HashMap;

fn dot(shade: u8) -> CursorSprite {
    CursorSprite::new(vec![shade, shade, shade, 255], 1, 1, (0.5, 0.5), 1)
}

fn pack(busy: Option<BusySpec>, frames: Vec<CursorSprite>) -> CursorPrep {
    CursorPrep {
        set: HashMap::from([(CursorType::Arrow, dot(1)), (CursorType::Busy, dot(2))]),
        track: CursorTrack::default(),
        click_ms: vec![],
        busy,
        busy_frames: frames,
        glass: false,
        masks: HashMap::new(),
        drags: vec![],
    }
}

fn spin(frames: u32) -> Option<BusySpec> {
    Some(BusySpec {
        anim: BusyAnim::Spin,
        fps: 24.0,
        frames,
    })
}

fn seen(cp: &CursorPrep, kind: CursorType, out_t: u32) -> (u8, f32) {
    let f = face(cp, kind, out_t).unwrap();
    (f.spr.bgra[0], f.pose.angle_deg)
}

#[test]
fn a_shape_the_pack_does_not_have_is_shown_as_the_arrow() {
    assert_eq!(seen(&pack(None, vec![]), CursorType::Move, 0), (1, 0.0));
}

#[test]
fn the_waiting_state_turns_its_one_picture_or_plays_its_own() {
    let still = pack(None, vec![]);
    assert_eq!(seen(&still, CursorType::Busy, 250), (2, 0.0));
    let turned = pack(spin(0), vec![]);
    assert_eq!(seen(&turned, CursorType::Busy, 250), (2, 90.0));
    assert_eq!(seen(&turned, CursorType::Arrow, 250), (1, 0.0));
    let played = pack(spin(2), vec![dot(10), dot(11)]);
    assert_eq!(seen(&played, CursorType::Busy, 0), (10, 0.0));
    assert_eq!(seen(&played, CursorType::Busy, 42), (11, 0.0));
}

#[test]
fn a_change_of_shape_hands_over_without_a_gap_and_settles() {
    let at = |m| shares((CursorType::Hand, CursorType::Arrow, m));
    for m in [0.0, 0.3, 0.8] {
        let s = at(m);
        assert_eq!(
            (s[0].kind, s[1].kind),
            (CursorType::Arrow, CursorType::Hand)
        );
        assert!((s[0].alpha + s[1].alpha - 1.0).abs() < 1e-6);
        assert!((0.7..=1.0).contains(&s[0].scale) && (0.7..=1.0).contains(&s[1].scale));
    }
    assert_eq!((at(0.0)[0].alpha, at(0.0)[0].scale), (1.0, 1.0));
    let done = at(1.0);
    assert_eq!((done.len(), done[0].alpha, done[0].scale), (1, 1.0, 1.0));
    let same = shares((CursorType::Hand, CursorType::Hand, 0.2));
    assert_eq!((same.len(), same[0].alpha), (1, 1.0));
}
