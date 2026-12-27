use super::*;
use crate::ai::context::take::tests::{ev, take};
use crate::ai::director::eyes::Eyes;
use crate::ai::screen::drawn::tool;
use crate::edit::model::EditDoc;
use crate::events::model::EventKind;

// The heading and the rows change at 6 s without a click.
struct Turning;

impl Eyes for Turning {
    fn recording(&mut self, at_ms: u32) -> Result<Frame, String> {
        Ok(tool((at_ms >= 6_000) as u32, "Plan a swim").f)
    }
    fn draft(&mut self, _: &EditDoc, _: u32) -> Result<Frame, String> {
        Err("not asked for".into())
    }
    fn film(&mut self, step_ms: u32, each: &mut dyn FnMut(u32, Frame)) {
        for at in (0..12_000).step_by(step_ms as usize) {
            each(at, self.recording(at).unwrap());
        }
    }
}

fn turning(click_ms: u32) -> Workspace {
    let down = ev(click_ms, EventKind::Down, 400, 400);
    let t = take(12_000, vec![ev(0, EventKind::Move, 100, 100), down]);
    Workspace::with(t, false, Box::new(Turning))
}

#[test]
fn a_page_that_changes_by_itself_is_told_and_is_not_dead() {
    let mut w = turning(1_000);
    let stirs = w.stirs();
    assert_eq!(stirs.len(), 1, "{stirs:?}");
    assert_eq!((stirs[0].from, stirs[0].to), (5_500, 6_000));
    let all = w.moments();
    let told = all.iter().any(|m| matches!(m.what, What::Stir(_)));
    assert!(told, "{all:?}");
    let still = |m: &&Moment| matches!(m.what, What::Quiet(_) | What::Idle(_));
    assert!(all
        .iter()
        .filter(still)
        .all(|m| m.to <= 5_500 || m.from >= 6_000));
}

#[test]
fn what_a_click_sets_going_belongs_to_the_click() {
    assert!(turning(5_800).stirs().is_empty());
}

#[test]
fn neighbours_that_change_are_one_stretch() {
    let part = |x: f32| vec![Area::of([x, 0.1, 0.1, 0.1])];
    let steps = [
        (500, part(0.1)),
        (1_000, part(0.3)),
        (1_500, vec![]),
        (2_000, vec![]),
        (2_500, part(0.5)),
    ];
    let all = found(&steps, |_| false);
    assert_eq!(all.len(), 2);
    assert_eq!((all[0].from, all[0].to), (0, 1_000));
    assert!((all[0].on.w - 0.3).abs() < 1e-4);
}
