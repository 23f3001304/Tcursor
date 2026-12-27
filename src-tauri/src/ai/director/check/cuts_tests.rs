use super::*;
use crate::ai::context::take::tests::{ev, take};
use crate::ai::director::eyes::{Eyes, Frame};
use crate::ai::director::tools::{run, tool};
use crate::ai::screen::drawn::{page, CARD, INK};
use crate::edit::model::EditDoc;
use crate::events::model::EventKind;
use serde_json::{json, Value};

// A dialog that fades in: pressed for at 5 s, seen from 5.1 s, there at 5.4 s.
struct FadingEyes;

impl Eyes for FadingEyes {
    fn recording(&mut self, ms: u32) -> Result<Frame, String> {
        let there = (ms as f32 - 5_100.0).clamp(0.0, 300.0) / 300.0;
        let ink = INK.map(|c| (240.0 + (c as f32 - 240.0) * there) as u8);
        let dialog = page(640, 360).rect([20, 20, 60, 20], 0, CARD);
        Ok(match ms {
            0..=5_100 => dialog.f,
            _ => dialog.rect([200, 80, 240, 200], 0, ink).f,
        })
    }
    fn draft(&mut self, _: &EditDoc, _: u32) -> Result<Frame, String> {
        Ok(page(640, 360).f)
    }
}

fn found(ops: Value) -> Vec<String> {
    let clicks = vec![
        ev(0, EventKind::Move, 100, 100),
        ev(5_000, EventKind::Down, 150, 80),
    ];
    let mut w = Workspace::with(take(20_000, clicks), false, Box::new(FadingEyes));
    let given = json!({"why": "Test", "ops": ops});
    let r = run(tool("apply").unwrap(), &mut w, &given);
    assert!(!r.text.contains("REFUSED"), "{}", r.text);
    halfway(&mut w)
}

fn change_over(at: f32) -> Value {
    json!([{"do": "split", "at": at}, {"do": "look", "look": "burn", "from": at, "to": at + 1.0}])
}

#[test]
fn a_change_over_that_holds_a_half_changed_page_is_named_with_better_times() {
    let said = found(change_over(5.25));
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with("look0 (burn)"), "{said:?}");
    assert!(said[0].contains("Move that edge to 5 or"), "{said:?}");
    for at in [4.0, 5.0, 5.05, 5.6, 9.0] {
        assert_eq!(found(change_over(at)), [""; 0], "{at}");
    }
}

#[test]
fn a_cut_shows_both_its_edges() {
    let cut = |from: f32, to: f32| found(json!([{"do": "cut", "from": from, "to": to}]));
    assert!(cut(5.25, 9.0)[0].starts_with("c0 meets"));
    assert!(cut(2.0, 5.25)[0].starts_with("c0 meets"));
    assert!(cut(5.6, 9.0).is_empty());
}

#[test]
fn an_app_that_flashes_up_between_two_colours_is_named() {
    let red = |id: &str, from: u32, to: u32| -> Look {
        let words = json!({"text": "Paid.", "behind": {"tone": "#d94425"}});
        let look =
            json!({"id": id, "look": "free-text", "start_ms": from, "end_ms": to, "words": words});
        serde_json::from_value(look).unwrap()
    };
    let clock = Clock::of(&EditDoc::default(), 20_000);
    let lines = |second: u32| {
        let looks = [red("look0", 1_000, 3_000), red("look1", second, 9_000)];
        flashes(&looks, &clock)
    };
    assert_eq!(lines(3_200).len(), 1);
    assert!(lines(3_200)[0].contains("3 s"), "{:?}", lines(3_200));
    assert!(lines(3_000).is_empty() && lines(5_000).is_empty());
}
